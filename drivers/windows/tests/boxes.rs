//! Types into real Windows text boxes, old and new, with the keyboard connected by hand. Nothing is
//! installed, and no window is shown except the small bubble.
#![cfg(windows)]

use lexidrift_core::feedback::Correction;
use lexidrift_core::keyboard::{KeyboardMode, KeyboardSettings, Noticed};
use lexidrift_core::profile::{KeyboardProfile, Profile, WordFix};
use lexidrift_core::speed::{Part, Speed};
use lexidrift_core::usage::Usage;
use lexidrift_keyboard::service::Service;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::LibraryLoader::LoadLibraryW;
use windows::Win32::UI::Controls::EM_SETSEL;
use windows::Win32::UI::Controls::RichEdit::{EM_SETEDITSTYLE, SES_USECTF};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetActiveWindow, SetFocus, SetKeyboardState};
use windows::Win32::UI::TextServices::{
    CLSID_TF_ThreadMgr, ITfContext, ITfKeyEventSink, ITfTextInputProcessorEx, ITfThreadMgr,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, DispatchMessageW, ES_MULTILINE, ES_PASSWORD, GetWindowTextW, MSG,
    PM_REMOVE, PeekMessageW, SendMessageW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CHAR, WM_KEYDOWN,
    WS_OVERLAPPEDWINDOW, WS_POPUP,
};
use windows::core::{HSTRING, Interface, w};

/// Lets Windows deliver what is waiting.
fn settle() {
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&message);
        }
    }
}

/// Puts the cursor in the box. Windows can refuse that while another program is busy with the focus, and then
/// the keyboard rightly does nothing, because there is no box to type in.
fn focus(parent: HWND, window: HWND) {
    let until = Instant::now() + Duration::from_secs(5);
    while unsafe { GetFocus() } != window {
        assert!(Instant::now() < until, "Windows did not give the test box the focus");
        unsafe {
            let _ = SetActiveWindow(parent);
            let _ = SetFocus(Some(window));
            if GetFocus() != window {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// A folder with a profile that corrects `teh` and `becuse`.
fn folder(name: &str, mode: KeyboardMode) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lexidrift-keyboard-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let fix = |typed: &str, word: &str| WordFix {
        typed: typed.into(),
        word: word.into(),
        count: 9,
        confidence: 0.7,
    };
    let keyboard = KeyboardProfile {
        layout: "en-us-qwerty".into(),
        lang: "en".into(),
        lines: 9,
        words: vec![fix("teh", "the"), fix("becuse", "because")],
        letters: vec![],
        waiting: vec![],
        test: None,
    };
    let profile = serde_json::to_string(&Profile::new(vec![keyboard])).unwrap();
    std::fs::write(dir.join("profile.json"), profile).unwrap();
    choose(&dir, &KeyboardSettings { mode, suggest: false, ..only_habits() });
    dir
}

/// Fixing common typos is off, so that a test shows one thing at a time.
fn only_habits() -> KeyboardSettings {
    KeyboardSettings { fix_typos: false, ..KeyboardSettings::default() }
}

fn choose(dir: &Path, settings: &KeyboardSettings) {
    std::fs::write(dir.join("keyboard.json"), serde_json::to_string(settings).unwrap()).unwrap();
}

/// One cursor at a time: tests side by side take the focus from each other.
static TURN: Mutex<()> = Mutex::new(());

struct Typist {
    _turn: MutexGuard<'static, ()>,
    class: String,
    window: HWND,
    parent: HWND,
    sink: ITfKeyEventSink,
    manager: ITfThreadMgr,
    dir: PathBuf,
}

impl Typist {
    fn new(class: &str, style: i32, dir: PathBuf) -> Self {
        Self::with(class, style, dir, || false)
    }

    fn with(class: &str, style: i32, dir: PathBuf, is_gone: fn() -> bool) -> Self {
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            LoadLibraryW(w!("msftedit.dll")).unwrap();
            let manager: ITfThreadMgr =
                CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER).unwrap();
            let client = manager.Activate().unwrap();
            let window = |class: &str, style, parent| {
                let class = HSTRING::from(class);
                let none = WINDOW_EX_STYLE(0);
                CreateWindowExW(none, &class, None, style, 0, 0, 600, 200, parent, None, None, None).unwrap()
            };
            let parent = window("Static", WS_OVERLAPPEDWINDOW | WS_POPUP, None);
            let child = windows::Win32::UI::WindowsAndMessaging::WS_CHILD | WINDOW_STYLE(style as u32);
            let window = window(class, child, Some(parent));
            SendMessageW(
                window,
                EM_SETEDITSTYLE,
                Some(WPARAM(SES_USECTF as usize)),
                Some(LPARAM(SES_USECTF as isize)),
            );
            focus(parent, window);
            let service: ITfTextInputProcessorEx =
                Service::with_folder(dir.clone(), Some("en-US".into()), is_gone).into();
            // Windows only lets installed keyboards listen for keys, so the test passes them on itself.
            let _ = service.ActivateEx(&manager, client, 0);
            let typist = Self {
                _turn: turn,
                class: class.to_owned(),
                window,
                parent,
                sink: service.cast().unwrap(),
                manager,
                dir,
            };
            typist.settle();
            typist
        }
    }

    fn settle(&self) {
        settle();
    }

    fn context(&self) -> Option<ITfContext> {
        unsafe { self.manager.GetFocus().ok()?.GetTop().ok() }
    }

    /// Presses a key the way a program does: ask first, then act, else type it.
    fn press(&self, c: char) {
        focus(self.parent, self.window);
        let key = WPARAM(match c {
            '\t' => 0x09,
            '\u{8}' => 0x08,
            ' ' => 0x20,
            c => c.to_ascii_uppercase() as usize,
        });
        let context = self.context();
        // Keys that someone really holds down on this computer, such as Ctrl, do not count here.
        unsafe { SetKeyboardState(&[0; 256]).unwrap() };
        let (context, none) = (context.as_ref(), LPARAM(0));
        let eaten = unsafe {
            self.sink.OnTestKeyDown(context, key, none).unwrap().as_bool()
                && self.sink.OnKeyDown(context, key, none).unwrap().as_bool()
        };
        if !eaten && c != '\t' {
            // The new box erases when the key goes down, the old one when the character arrives.
            let erases_early = self.class == "RICHEDIT50W" && c == '\u{8}';
            let message = if erases_early { WM_KEYDOWN } else { WM_CHAR };
            unsafe { SendMessageW(self.window, message, Some(WPARAM(c as usize)), Some(LPARAM(1))) };
        }
        self.settle();
    }

    /// Types this text; `<` is Backspace and `>` is Tab.
    fn types(&self, text: &str) -> String {
        for c in text.chars() {
            self.press(match c {
                '<' => '\u{8}',
                '>' => '\t',
                c => c,
            });
        }
        let mut buffer = [0; 512];
        let length = unsafe { GetWindowTextW(self.window, &mut buffer) } as usize;
        String::from_utf16_lossy(&buffer[..length]).replace("\r\n", "\n")
    }

    /// The person clicks somewhere else.
    fn leave(&self) {
        unsafe { self.sink.OnSetFocus(false).unwrap() };
    }

    fn usage(&self) -> Option<Usage> {
        let json = std::fs::read_to_string(self.dir.join("usage.json")).ok()?;
        Some(serde_json::from_str(&json).unwrap())
    }

    fn corrections(&self) -> Vec<Correction> {
        let lines = std::fs::read_to_string(self.dir.join("feedback.jsonl")).unwrap_or_default();
        lines.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    }

    fn speed(&self) -> Speed {
        let json = std::fs::read_to_string(self.dir.join("speed.json")).unwrap_or_default();
        serde_json::from_str(&json).unwrap_or_default()
    }

    fn noticed(&self) -> Vec<(String, String, usize)> {
        let Ok(json) = std::fs::read_to_string(self.dir.join("noticed.json")) else { return vec![] };
        let noticed: Noticed = serde_json::from_str(&json).unwrap();
        noticed.words.into_iter().map(|w| (w.typed, w.word, w.count)).collect()
    }
}

impl Drop for Typist {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.parent);
            let _ = self.manager.Deactivate();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The box of Notepad and most dialogs, and the one of WordPad, which shares its text the new way.
const BOXES: [(&str, i32); 3] = [("Edit", 0), ("Edit", ES_MULTILINE), ("RICHEDIT50W", ES_MULTILINE)];

fn each_box(name: &str, mode: KeyboardMode, check: impl Fn(&Typist)) {
    for (i, (class, style)) in BOXES.into_iter().enumerate() {
        println!("{class} {style}");
        check(&Typist::new(class, style, folder(&format!("{name}{i}"), mode)));
    }
}

#[test]
fn assistive_fixes_and_backspace_brings_it_back() {
    each_box("assistive", KeyboardMode::Assistive, |typist| {
        assert_eq!(typist.types("Teh dog, becuse "), "The dog, because ");
        assert_eq!(typist.types("<"), "The dog, becuse ");
        assert_eq!(typist.types("<< "), "The dog, becus ", "then it erases as always");
        assert_eq!(typist.types("teh cat< "), "The dog, becus the ca ");
        assert_eq!(typist.noticed(), [], "this mode does not learn");
        typist.leave();
        assert!(typist.usage().is_none(), "and it does not count");
    });
}

#[test]
fn a_fix_in_the_middle_leaves_the_rest_alone() {
    each_box("middle", KeyboardMode::Assistive, |typist| {
        typist.types("see  dog");
        unsafe { SendMessageW(typist.window, EM_SETSEL, Some(WPARAM(4)), Some(LPARAM(4))) };
        assert_eq!(typist.types("teh "), "see the  dog");
        assert_eq!(typist.types("a"), "see the a dog", "the cursor is behind the space");
        unsafe { SendMessageW(typist.window, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(3))) };
        assert_eq!(typist.types(" "), "  the a dog", "a selection is replaced as always");
    });
}

#[test]
fn learning_only_notices() {
    each_box("learning", KeyboardMode::Learning, |typist| {
        assert_eq!(typist.types("teh <<<he "), "the ");
        assert_eq!(typist.types("teh cat "), "the teh cat ");
        assert_eq!(typist.noticed(), [("teh".into(), "the".into(), 1)]);
        let files: Vec<_> = std::fs::read_dir(&typist.dir).unwrap().map(|f| f.unwrap().file_name()).collect();
        assert_eq!(files.len(), 4, "two files to read, the word pairs and their lock: {files:?}");
    });
}

#[test]
fn counts_without_keeping_the_text() {
    each_box("counts", KeyboardMode::Both, |typist| {
        typist.types("teh cta <<<at qwrtz ");
        assert!(typist.usage().is_none(), "saved now and then, not at every word");
        typist.leave();
        let counts = typist.usage().unwrap().total();
        assert_eq!((counts.words, counts.characters), (4, 18), "teh, cta, cat and qwrtz with their spaces");
        assert_eq!((counts.misspelled, counts.fixed_by_you, counts.fixed_by_keyboard), (3, 1, 1));
        typist.types("teh <");
        typist.leave();
        let counts = typist.usage().unwrap().total();
        assert_eq!((counts.words, counts.fixed_by_keyboard, counts.taken_back), (5, 2, 1));
        let saved = std::fs::read_to_string(typist.dir.join("usage.json")).unwrap();
        assert!(!saved.contains("teh") && !saved.contains("cat"), "{saved}");
        assert!(!typist.dir.join("misspelled.json").exists(), "only when the person wants it");
    });
}

#[test]
fn misspelled_words_are_kept_when_wanted() {
    let dir = folder("kept", KeyboardMode::Learning);
    choose(&dir, &KeyboardSettings { mode: KeyboardMode::Learning, keep_misspelled: true, ..only_habits() });
    let typist = Typist::new("Edit", 0, dir);
    typist.types("recieve Recieve table ");
    let kept: Noticed =
        serde_json::from_str(&std::fs::read_to_string(typist.dir.join("misspelled.json")).unwrap()).unwrap();
    let kept: Vec<_> = kept.words.iter().map(|w| (w.typed.as_str(), w.word.as_str(), w.count)).collect();
    assert_eq!(kept, [("recieve", "receive", 1)], "a capital may be a name");
}

#[test]
fn both_fixes_and_notices() {
    each_box("both", KeyboardMode::Both, |typist| {
        assert_eq!(typist.types("teh cta <<<at "), "the cat ");
        assert_eq!(typist.noticed(), [("cta".into(), "cat".into(), 1)]);
    });
}

#[test]
fn refused_fixes_are_saved_and_the_words_before_only_when_wanted() {
    each_box("refused", KeyboardMode::Both, |typist| {
        assert_eq!(typist.types("see teh "), "see the ");
        assert_eq!(typist.types("<<<<<ten "), "see ten ");
        let saved = |before: &str| {
            let (lang, typed, right) = ("en".into(), "teh".into(), "ten".into());
            Correction { lang, before: before.into(), typed, right, refused: Some("the".into()) }
        };
        assert_eq!(typist.corrections(), [saved("")]);
        let mode = KeyboardMode::Both;
        choose(&typist.dir, &KeyboardSettings { mode, keep_sentences: true, ..only_habits() });
        typist.leave();
        typist.types("becuse <");
        typist.types("a ");
        assert_eq!(typist.corrections().len(), 2);
        assert_eq!(typist.corrections()[1].before, "see ten");
        assert_eq!(typist.corrections()[1].right, "becuse", "kept as it was");
    });
    each_box("refused-assistive", KeyboardMode::Assistive, |typist| {
        typist.types("teh <<<<<ten ");
        assert_eq!(typist.corrections(), []);
    });
}

#[test]
fn the_model_in_the_app_helps_only_when_it_is_on_and_open() {
    for (i, (class, style)) in BOXES.into_iter().enumerate() {
        let dir = folder(&format!("model{i}"), KeyboardMode::Assistive);
        let model = lexidrift_model::Model::built_in().unwrap();
        let own = Default::default();
        let app = lexidrift_link::Server::start(&dir, move |question| model.fix(question, &own)).unwrap();
        let typist = Typist::new(class, style, dir.clone());
        assert_eq!(typist.types("a letter frmo "), "a letter frmo ", "off");
        let mode = KeyboardMode::Assistive;
        choose(&dir, &KeyboardSettings { mode, suggest: false, use_model: true, ..only_habits() });
        assert_eq!(typist.types("frmo "), "a letter frmo from ");
        assert_eq!(typist.types("<"), "a letter frmo frmo ", "Backspace brings it back");
        assert_eq!(typist.types("teh "), "a letter frmo frmo the ", "habits as always");
        typist.leave();
        assert!(typist.speed().days.is_empty(), "nothing is timed in this mode");
        let mode = KeyboardMode::Both;
        choose(&dir, &KeyboardSettings { mode, suggest: false, use_model: true, ..only_habits() });
        typist.types("wrok <<<<<<");
        typist.leave();
        let speed = typist.speed();
        assert_eq!(speed.total(Part::Asking).count(), 1, "asked once, though Windows asks twice");
        assert_eq!(speed.total(Part::Keyboard).count(), 1);
        drop(app);
        assert_eq!(typist.types("taht teh "), "a letter frmo frmo the taht the ", "the app is closed");
    }
}

#[test]
fn suggest_waits_for_tab() {
    for (i, (class, style)) in BOXES.into_iter().enumerate() {
        let dir = folder(&format!("suggest{i}"), KeyboardMode::Learning);
        choose(&dir, &KeyboardSettings { mode: KeyboardMode::Learning, ..only_habits() });
        let typist = Typist::new(class, style, dir);
        assert_eq!(typist.types("teh "), "teh ");
        assert_eq!(typist.types(">"), "the ");
        assert_eq!(typist.types("<"), "teh ", "Backspace brings it back here too");
        assert_eq!(typist.types("becuse a>"), "teh becuse a", "typing on is a no");
    }
}

#[test]
fn common_typos_are_fixed_by_default() {
    for (i, (class, style)) in BOXES.into_iter().enumerate() {
        let dir = folder(&format!("typos{i}"), KeyboardMode::Assistive);
        choose(&dir, &KeyboardSettings::default());
        let typist = Typist::new(class, style, dir.clone());
        assert_eq!(typist.types("a frmo "), "a from ");
        assert_eq!(typist.types("<"), "a frmo ", "Backspace brings it back");
        assert_eq!(typist.types("frmo "), "a frmo frmo ", "and then it stays");
        assert_eq!(typist.types("dont "), "a frmo frmo don't ");
        choose(&dir, &only_habits());
        assert!(typist.types("wrok ").ends_with(" wrok "), "off");
    }
}

/// `recieve` is not in the profile, so it is only offered, also in the mode that fixes.
#[test]
fn spelling_waits_for_tab_in_every_mode() {
    for (i, mode) in [KeyboardMode::Learning, KeyboardMode::Assistive].into_iter().enumerate() {
        let dir = folder(&format!("spelling{i}"), mode);
        choose(&dir, &KeyboardSettings { mode, ..only_habits() });
        let typist = Typist::new("RICHEDIT50W", ES_MULTILINE, dir);
        assert_eq!(typist.types("recieve "), "recieve ");
        assert_eq!(typist.types(">"), "receive ");
        assert_eq!(typist.types("Recieve >"), "receive Recieve ", "a capital may be a name");
    }
}

#[test]
fn off_and_skipped_programs_only_type() {
    let dir = folder("off", KeyboardMode::Off);
    let typist = Typist::new("Edit", 0, dir.clone());
    assert_eq!(typist.types("teh "), "teh ");
    let this = std::env::current_exe().unwrap().file_name().unwrap().to_string_lossy().to_lowercase();
    choose(&dir, &KeyboardSettings { mode: KeyboardMode::Both, off_in: vec![this], ..only_habits() });
    assert_eq!(typist.types("teh cta <<<at "), "teh teh cat ");
    assert_eq!(typist.noticed(), []);
    // A change in the app counts at once.
    choose(&dir, &KeyboardSettings::default());
    assert_eq!(typist.types("teh "), "teh teh cat the ");
}

#[test]
fn it_stops_at_once_when_it_is_taken_away() {
    static GONE: AtomicBool = AtomicBool::new(false);
    let dir = folder("gone", KeyboardMode::Both);
    choose(&dir, &KeyboardSettings { mode: KeyboardMode::Both, ..only_habits() });
    let typist = Typist::with("Edit", 0, dir, || GONE.load(Ordering::Relaxed));
    assert_eq!(typist.types("teh "), "the ");
    GONE.store(true, Ordering::Relaxed);
    assert_eq!(typist.types("teh cta <<<at recieve >"), "the teh cat recieve ", "no fix and no suggestion");
    assert_eq!(typist.noticed(), [], "and it learns nothing");
}

#[test]
fn passwords_are_never_touched() {
    for (i, class) in ["Edit", "RICHEDIT50W"].into_iter().enumerate() {
        let typist = Typist::new(class, ES_PASSWORD, folder(&format!("password{i}"), KeyboardMode::Both));
        assert_eq!(typist.types("teh cta <<<at "), "teh cat ", "{class}");
        assert_eq!(typist.noticed(), []);
    }
}
