//! The part Windows talks to: it hears about keys and decides whether to fix a word.

use crate::bubble::Bubble;
use crate::files::{Files, standard_folder};
use crate::text::TextBox;
use lexidrift_core::correct::{Corrector, Dictionary};
use lexidrift_core::keyboard::KeyboardMode;
use lexidrift_core::live::{Change, Live};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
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
}

struct State {
    live: Live,
    files: Files,
    /// `None` for a language Windows has no word list for.
    lists: HashMap<String, Option<Box<dyn Dictionary>>>,
    bubble: Bubble,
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
        Self::with_folder(standard_folder(), None)
    }

    pub fn with_folder(folder: PathBuf, lang: Option<String>) -> Self {
        let program = std::env::current_exe().ok();
        let program = program.as_deref().and_then(|p| p.file_name()).unwrap_or_default();
        let state = State {
            live: Live::default(),
            files: Files::new(folder),
            lists: HashMap::new(),
            bubble: Bubble::default(),
        };
        Self {
            connection: RefCell::default(),
            client: Cell::default(),
            program: program.to_string_lossy().into_owned(),
            lang,
            state: RefCell::new(state),
        }
    }

    /// The change this key should make instead of what it normally does.
    fn change(&self, key: Key, text: &TextBox) -> Option<Change> {
        // Asking Windows about a word can let another key in. That one just types.
        let mut state = self.state.try_borrow_mut().ok()?;
        let State { live, files, lists, bubble } = &mut *state;
        let spelling = files.settings().spelling;
        let mode = files.settings().mode_in(&self.program);
        if mode == KeyboardMode::Off {
            return None;
        }
        match key {
            Key::Tab => bubble.is_shown().then(|| live.accept(&text.around()?.before)).flatten(),
            Key::Backspace => {
                let before = text.around()?.before;
                let undo = live.backspace(&before);
                if undo.is_none() && mode.learns() {
                    live.erasing(&before);
                }
                undo
            }
            Key::Space => {
                let around = text.around()?;
                let tag = self.lang.clone().or_else(language)?;
                let folder = files.dictionaries();
                let open = || lexidrift_words::open_quickly(&tag, &folder);
                let list = lists.entry(tag.clone()).or_insert_with(open).as_deref()?;
                // What a person learned counts in every country that writes the language.
                let lang = tag.split('-').next()?;
                if mode.learns()
                    && let Some((typed, word)) = live.noticed(list, &around.before)
                {
                    let _ = files.notice(lang, typed, word);
                }
                if mode == KeyboardMode::Learning {
                    return None;
                }
                let own = files.keyboard(lang).and_then(|keyboard| {
                    live.space(&Corrector::new(keyboard, list), &around.before, around.after)
                });
                if own.is_some() && mode.fixes() {
                    return own;
                }
                let guess = || live.spelling(list, &around.before, around.after).filter(|_| spelling);
                let change = own.or_else(guess)?;
                // An offer that cannot be seen must not change what Tab does.
                if bubble.show(&format!("{}  \u{21e5} Tab", change.insert.trim_end()), text.place()?) {
                    live.offer(change);
                }
                None
            }
        }
    }

    fn moved_on(&self, key: WPARAM) {
        if let Ok(mut state) = self.state.try_borrow_mut() {
            state.bubble.hide();
            if goes_elsewhere(key) { state.live.left() } else { state.live.moved_on() }
        }
    }

    /// Whether this key fixes, takes or undoes something. With `act`, also does it.
    fn key_down(&self, context: Option<&ITfContext>, key: WPARAM, act: bool) -> Option<()> {
        if is_modifier(key) {
            return None;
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
        match kind {
            Key::Space | Key::Tab => state.live.fixed(change),
            Key::Backspace => state.live.undone(),
        }
        Some(())
    }

    /// A fault in here must not take the other program down with it.
    fn safely(&self, context: Ref<ITfContext>, key: WPARAM, act: bool) -> BOOL {
        let work = || self.key_down(context.as_ref(), key, act).is_some();
        catch_unwind(AssertUnwindSafe(work)).unwrap_or(false).into()
    }
}

impl Default for Service {
    fn default() -> Self {
        Self::new()
    }
}

/// Space, Backspace or Tab pressed without Ctrl, Alt or the Windows key.
fn plain_key(key: WPARAM) -> Option<Key> {
    // SAFETY: only reads the state of the keys.
    let held = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
    if [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN].into_iter().any(held) {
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
