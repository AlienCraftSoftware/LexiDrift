//! The part Windows talks to: it hears about keys and decides whether to fix a word.

use crate::bubble::Bubble;
use crate::counter::Counter;
use crate::files::{Files, standard_folder};
use crate::model::App;
use crate::setup::is_gone;
use crate::text::TextBox;
use lexidrift_core::correct::{Dictionary, spelling};
use lexidrift_core::keyboard::KeyboardMode;
use lexidrift_core::live::{Act, Change, Help, Live, last_word};
use lexidrift_core::map::plain_word;
use lexidrift_model::CommonTypos;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::time::Instant;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Globalization::LCIDToLocaleName;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardLayout, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SPACE,
    VK_TAB,
};
use windows::Win32::UI::TextServices::{
    ITfContext, ITfKeyEventSink, ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfTextInputProcessor_Impl,
    ITfTextInputProcessorEx, ITfTextInputProcessorEx_Impl, ITfThreadMgr, TF_TMAE_SECUREMODE,
};
use windows::core::{BOOL, GUID, IUnknownImpl, Interface, Ref, Result, implement};

#[implement(ITfTextInputProcessorEx, ITfKeyEventSink)]
pub struct Service {
    /// What Windows needs to hear when the keyboard is switched off.
    connection: RefCell<Option<(ITfKeystrokeMgr, u32)>>,
    client: Cell<u32>,
    /// The program this runs in, such as `notepad.exe`.
    program: String,
    /// `None` follows the keyboard in use.
    lang: Option<String>,
    state: RefCell<State>,
    /// Whether it was taken away from Windows.
    is_gone: fn() -> bool,
}

struct State {
    live: Live,
    files: Files,
    /// `None` for a language Windows has no word list for.
    lists: HashMap<String, Option<Box<dyn Dictionary>>>,
    bubble: Bubble,
    counter: Counter,
    model: App,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    Space,
    Backspace,
    /// Takes the fix in the bubble.
    Tab,
}

impl Service {
    pub fn new() -> Self {
        Self::with_folder(standard_folder(), None, is_gone)
    }

    pub fn with_folder(folder: PathBuf, lang: Option<String>, is_gone: fn() -> bool) -> Self {
        let program = std::env::current_exe().ok();
        let program = program.as_deref().and_then(|p| p.file_name()).unwrap_or_default();
        let state = State {
            live: Live::default(),
            model: App::new(folder.clone()),
            files: Files::new(folder),
            lists: HashMap::new(),
            bubble: Bubble::default(),
            counter: Counter::default(),
        };
        Self {
            connection: RefCell::default(),
            client: Cell::default(),
            program: program.to_string_lossy().into_owned(),
            lang,
            state: RefCell::new(state),
            is_gone,
        }
    }

    /// The change this key should make instead of what it normally does.
    fn change(&self, key: Key, text: &TextBox) -> Option<Change> {
        // Open programs keep it loaded after it was taken away from Windows. Then it only types.
        if (self.is_gone)() {
            return None;
        }
        // Asking Windows about a word can let another key in. That one just types.
        let mut state = self.state.try_borrow_mut().ok()?;
        let State { live, files, lists, bubble, counter, model } = &mut *state;
        let (suggest, keep) = (files.settings().suggest, files.settings().keep_misspelled);
        let fix_typos = files.settings().fix_typos;
        let (use_model, sentences) = (files.settings().use_model, files.settings().keep_sentences);
        let mode = files.settings().mode_in(&self.program);
        if mode == KeyboardMode::Off {
            return None;
        }
        match key {
            Key::Tab => bubble.is_shown().then(|| live.accept(&text.around()?.before)).flatten(),
            Key::Backspace => live.on_backspace(mode, &text.around()?.before),
            Key::Space => {
                let Some(around) = text.around() else {
                    counter.left();
                    return None;
                };
                let tag = self.lang.clone().or_else(language)?;
                let folder = files.dictionaries();
                let open = || lexidrift_words::open_quickly(&tag, &folder);
                let list = lists.entry(tag.clone()).or_insert_with(open).as_deref()?;
                // What a person learned counts in every country that writes the language.
                let lang = tag.split('-').next()?;
                let keyboard = files.keyboard(lang);
                let asks = if use_model { Some(&*model as _) } else { None };
                let typos = if fix_typos { Some(&CommonTypos as _) } else { None };
                let help = Help { lang, keyboard, dictionary: list, typos, model: asks };
                let done = live.on_space((mode, suggest), help, &around.before, around.after);
                let took = model.took();
                if mode.learns() {
                    counter.time_space();
                    if let Some((part, time)) = took {
                        counter.time(part, time);
                    }
                }
                if let Some(mut correction) = done.correction {
                    // Words that are no words are in `noticed.json` already.
                    let refused = correction.refused.is_some();
                    let wanted = if done.noticed.is_some() { sentences } else { use_model };
                    if !sentences {
                        correction.before.clear();
                    }
                    if refused || wanted {
                        let _ = files.correct(&correction);
                    }
                }
                if let Some(word) = done.word
                    && counter.word(lang, &word, done.noticed.is_some())
                    && word.misspelled
                    && keep
                {
                    let typed = last_word(&around.before).1;
                    if let Some(guess) = spelling(list, typed) {
                        let _ = files.misspelled(lang, plain_word(typed), plain_word(&guess));
                    }
                }
                if let Some((typed, word)) = done.noticed {
                    let _ = files.notice(lang, typed, word);
                }
                counter.save_sometimes(files);
                match done.act {
                    Act::Fix(change) => return Some(change),
                    // An offer that cannot be seen must not change what Tab does.
                    Act::Offer(change)
                        if bubble
                            .show(&format!("{}  \u{21e5} Tab", change.insert.trim_end()), text.place()?) =>
                    {
                        live.offer(change);
                    }
                    Act::Offer(_) | Act::Type => {}
                }
                None
            }
        }
    }

    fn moved_on(&self, key: WPARAM) {
        if let Ok(mut state) = self.state.try_borrow_mut() {
            state.bubble.hide();
            if goes_elsewhere(key) {
                state.live.left();
                state.counter.left();
                state.model.forget();
            } else {
                state.live.moved_on();
            }
        }
    }

    /// Whether this key fixes, takes or undoes something. With `act`, also does it.
    fn key_down(&self, context: Option<&ITfContext>, key: WPARAM, act: bool) -> Option<()> {
        if is_modifier(key) {
            return None;
        }
        if let Ok(mut state) = self.state.try_borrow_mut()
            && !shortcut()
        {
            state.counter.key(key.0 != usize::from(VK_SPACE.0));
        }
        let change = plain_key(key).and_then(|kind| {
            if kind == Key::Space {
                self.moved_on(key);
            }
            let text = TextBox::focused(context, self.client.get())?;
            Some((kind, self.change(kind, &text)?, text))
        });
        let Some((kind, change, text)) = change else {
            // Space may just have made an offer.
            if plain_key(key) != Some(Key::Space) {
                self.moved_on(key);
            }
            return None;
        };
        if !act {
            return Some(());
        }
        // Not borrowed here: the program may answer the change with calls of its own.
        if !text.apply(&change) {
            return None;
        }
        let mut state = self.state.try_borrow_mut().ok()?;
        state.bubble.hide();
        let mode = state.files.settings().mode_in(&self.program);
        if mode.learns() {
            state.counter.change(match kind {
                Key::Space => |counts| counts.fixed_by_keyboard += 1,
                Key::Tab => |counts| counts.suggestions_taken += 1,
                Key::Backspace => |counts| counts.taken_back += 1,
            });
        }
        match kind {
            Key::Space | Key::Tab => state.live.fixed(change),
            Key::Backspace => state.live.undone(),
        }
        Some(())
    }

    /// A fault in here must not take the other program down with it.
    fn safely(&self, context: Ref<ITfContext>, key: WPARAM, act: bool) -> BOOL {
        let work = || {
            let started = Instant::now();
            let done = self.key_down(context.as_ref(), key, act).is_some();
            if let Ok(mut state) = self.state.try_borrow_mut() {
                state.counter.handled(started.elapsed(), done && !act);
            }
            done
        };
        catch_unwind(AssertUnwindSafe(work)).unwrap_or(false).into()
    }
}

impl Default for Service {
    fn default() -> Self {
        Self::new()
    }
}

/// Ctrl, Alt or the Windows key is held.
fn shortcut() -> bool {
    // SAFETY: only reads the state of the keys.
    let held = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
    [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN].into_iter().any(held)
}

/// Space, Backspace or Tab pressed without Ctrl, Alt or the Windows key.
fn plain_key(key: WPARAM) -> Option<Key> {
    if shortcut() {
        return None;
    }
    match VIRTUAL_KEY(key.0 as u16) {
        VK_SPACE => Some(Key::Space),
        VK_BACK => Some(Key::Backspace),
        VK_TAB => Some(Key::Tab),
        _ => None,
    }
}

/// Shift, Ctrl, Alt and Caps Lock type nothing themselves.
fn is_modifier(key: WPARAM) -> bool {
    matches!(key.0, 0x10..=0x12 | 0x14 | 0xa0..=0xa5)
}

/// Tab, Enter, Escape, Page Up to the arrows, and Delete.
fn goes_elsewhere(key: WPARAM) -> bool {
    matches!(key.0, 0x09 | 0x0d | 0x1b | 0x21..=0x28 | 0x2e)
}

/// The language and country of the keyboard in use, such as `en-US`.
fn language() -> Option<String> {
    let mut name = [0; 85];
    // SAFETY: reads the keyboard of this thread, and passes the buffer with its length.
    let length = unsafe {
        let layout = GetKeyboardLayout(0).0 as usize;
        LCIDToLocaleName((layout & 0xffff) as u32, Some(&mut name), 0)
    };
    // The length counts the zero at the end.
    let name = name.get(..usize::try_from(length).ok()?.checked_sub(1)?)?;
    Some(String::from_utf16_lossy(name))
}

impl ITfTextInputProcessor_Impl for Service_Impl {
    fn Activate(&self, manager: Ref<ITfThreadMgr>, client: u32) -> Result<()> {
        self.ActivateEx(manager, client, 0)
    }

    fn Deactivate(&self) -> Result<()> {
        if let Some((keys, client)) = self.connection.take() {
            // SAFETY: the same client that was connected.
            unsafe { keys.UnadviseKeyEventSink(client)? };
        }
        if let Ok(mut state) = self.state.try_borrow_mut() {
            state.live.left();
            state.bubble = Bubble::default();
            let State { counter, files, .. } = &mut *state;
            counter.save(files);
        }
        Ok(())
    }
}

impl ITfTextInputProcessorEx_Impl for Service_Impl {
    fn ActivateEx(&self, manager: Ref<ITfThreadMgr>, client: u32, flags: u32) -> Result<()> {
        self.client.set(client);
        // On the screen where Windows asks for a password, it only types.
        if flags & TF_TMAE_SECUREMODE != 0 {
            return Ok(());
        }
        let keys: ITfKeystrokeMgr = manager.ok()?.cast()?;
        let sink: ITfKeyEventSink = self.to_object().to_interface();
        // SAFETY: the sink is kept alive by Windows until `Deactivate`.
        unsafe { keys.AdviseKeyEventSink(client, &sink, true)? };
        self.connection.replace(Some((keys, client)));
        Ok(())
    }
}

impl ITfKeyEventSink_Impl for Service_Impl {
    fn OnSetFocus(&self, _: BOOL) -> Result<()> {
        if let Ok(mut state) = self.state.try_borrow_mut() {
            state.live.left();
            state.bubble.hide();
            let State { counter, files, .. } = &mut *state;
            counter.left();
            counter.save(files);
        }
        Ok(())
    }

    fn OnTestKeyDown(&self, context: Ref<ITfContext>, key: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(self.safely(context, key, false))
    }

    fn OnKeyDown(&self, context: Ref<ITfContext>, key: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(self.safely(context, key, true))
    }

    fn OnTestKeyUp(&self, _: Ref<ITfContext>, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnKeyUp(&self, _: Ref<ITfContext>, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnPreservedKey(&self, _: Ref<ITfContext>, _: *const GUID) -> Result<BOOL> {
        Ok(false.into())
    }
}
