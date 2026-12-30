use super::*;
use iced::keyboard::{self, Key, Location, Modifiers, key, key::Physical};
use lexidrift_core::analyze::MistakeKind;
use lexidrift_core::keyboard::{KeyboardMode, Noticed};
use lexidrift_core::speed::{Part, Speed};
use std::time::Duration;

mod pictures;

fn send(app: &mut App, at: Instant, key: Key, code: key::Code, down: bool) {
    let physical_key = Physical::Code(code);
    let (modified_key, modifiers, location) = (key.clone(), Modifiers::empty(), Location::Standard);
    let event = if down {
        keyboard::Event::KeyPressed {
            key,
            modified_key,
            physical_key,
            location,
            modifiers,
            text: None,
            repeat: false,
        }
    } else {
        keyboard::Event::KeyReleased { key, modified_key, physical_key, location, modifiers }
    };
    let _ = app.update(Message::Event(at, Event::Keyboard(event)));
}

#[test]
fn a_whole_round_is_typed_saved_and_loaded_again() {
    let dir = std::env::temp_dir().join(format!("lexidrift-round-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    let _ = app.update(Message::Set(Setting::Cue(Some(Cue::See))));
    let _ = app.update(Message::Pasted(Some("do do od".to_owned())));
    let _ = app.update(Message::Start);

    // Looking away throws the line away, and Enter starts it again.
    let unfocused = || Message::Event(Instant::now(), Event::Window(window::Event::Unfocused));
    let _ = app.update(unfocused());
    let enter = || Key::Named(key::Named::Enter);
    send(&mut app, Instant::now(), enter(), key::Code::Enter, true);

    let mut at = Instant::now() + Duration::from_millis(400);
    for (c, code) in [
        ("d", key::Code::KeyD),
        ("o", key::Code::KeyO),
        (" ", key::Code::Space),
        ("o", key::Code::KeyO),
        ("d", key::Code::KeyD),
        (" ", key::Code::Space),
        ("o", key::Code::KeyO),
        ("d", key::Code::KeyD),
    ] {
        let key = if c == " " { Key::Named(key::Named::Space) } else { Key::Character(c.into()) };
        send(&mut app, at, key.clone(), code, true);
        send(&mut app, at + Duration::from_millis(60), key, code, false);
        at += Duration::from_millis(150);
    }
    send(&mut app, at, enter(), key::Code::Enter, true);

    let Screen::Results(report) = &app.screen else { panic!("the round should be over") };
    let lines = &report.lines;
    assert_eq!(lines[0].trial.typed, "do od od");
    let mistakes = &lines[0].analysis.mistakes;
    assert_eq!(mistakes.len(), 1);
    assert_eq!((mistakes[0].kind, mistakes[0].word.as_str()), (MistakeKind::Swapped, "do"));
    assert_eq!(lines[0].analysis.intervals_ms(), vec![150.0; 7]);

    let trial = lines[0].trial.clone();
    let _ = app.update(Message::Set(Setting::Language("en".to_owned())));
    click(&mut app, "See the report");
    let Screen::Report(report) = &app.screen else { panic!("the report should be open") };
    assert_eq!((report.lines.len(), report.number, report.map.lines), (1, 1, 1));
    send(&mut app, at, Key::Named(key::Named::Escape), key::Code::Escape, true);
    assert!(matches!(app.screen, Screen::Results(_)), "back to the gauges");
    click(&mut app, "See the report");
    click(&mut app, "All reports");
    assert!(matches!(&app.screen, Screen::Reports(list) if list.rounds.len() == 1));
    click(&mut app, "My text, See it");
    let Screen::Report(report) = &app.screen else { panic!("a line of the list should open its report") };
    assert!(report.from_list);
    click(&mut app, "Save as PDF");
    assert!(app.printing, "Edge would start now");
    assert!(app.update(Message::Print).units() == 0, "not twice at once");
    let path = dir.join("reports/x.pdf");
    let _ = app.update(Message::Printed(Ok(Saved::Pdf(path))));
    assert!(!app.printing && app.notice.take().is_some_and(|n| n.contains("x.pdf")));
    let _ = app.update(Message::Printed(Err("no room".to_owned())));
    assert!(app.notice.take().is_some_and(|n| n.contains("no room")));
    for words in Translator::for_app() {
        app.settings.language = words.code().to_owned();
        let Screen::Report(report) = &app.screen else { panic!("still the report") };
        for page in [crate::print::round(&app, report), crate::print::all(&app)] {
            let body = page.split_once("</style>").unwrap().1;
            assert!(!body.contains('{'), "an empty place in {}", words.name());
        }
    }
    app.settings.language = "en".to_owned();
    click_left_of(&mut app, "Report");
    assert!(matches!(app.screen, Screen::Reports(_)), "back to the list");

    let mut again = App::new(dir.clone());
    assert_eq!(again.notice, None);
    assert_eq!(again.done.len(), 1);
    assert_eq!(again.done[0].trial, trial);
    assert_eq!(again.settings, app.settings);

    let _ = again.update(Message::Map(Period::LastSession));
    let Screen::Map(shown) = &again.screen else { panic!("the map should be open") };
    assert_eq!((shown.map.words[0].word.as_str(), shown.map.words[0].typed.as_str()), ("do", "od"));
    let file: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("map.json")).unwrap()).unwrap();
    assert_eq!(file["maps"][0]["words"][0]["typed"], "od");
    assert!(!file["graphs"][0]["edges"].as_array().unwrap().is_empty());
    let profile = std::fs::read_to_string(dir.join("profile.json")).unwrap();
    let profile = lexidrift_core::profile::Profile::parse(&profile).unwrap();
    assert_eq!(profile.keyboards, again.keyboards);
    assert_eq!((profile.keyboards.len(), profile.keyboards[0].lines), (1, 1));
    assert_eq!(profile.keyboards[0].words, [], "one round is not a habit");
    drop((app, again));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_theme_follows_windows_until_a_mode_is_chosen_and_is_remembered() {
    let dir = std::env::temp_dir().join(format!("lexidrift-theme-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    let _ = app.update(Message::SystemMode(theme::Mode::Dark));
    assert_eq!(app.mode(), Mode::Light, "light is the standard, whatever Windows uses");
    let _ = app.update(Message::Set(Setting::Mode(ModeChoice::System)));
    let _ = app.update(Message::Set(Setting::Accent(Accent::Green)));
    assert_eq!(app.mode(), Mode::Dark);
    let _ = app.update(Message::SystemMode(theme::Mode::Light));
    assert_eq!(app.mode(), Mode::Light);

    let again = App::new(dir.clone());
    assert_eq!((again.settings.mode, again.settings.accent), (ModeChoice::System, Accent::Green));
    drop((app, again));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn settings_saved_before_themes_existed_still_load() {
    let old: Settings = serde_json::from_str(r#"{"layout":"ar-windows-101","text_size":48.0}"#).unwrap();
    assert_eq!((old.mode, old.accent, old.text_size), (ModeChoice::Light, Accent::Coral, 48.0));
    assert_eq!(old.language, lexidrift_i18n::AUTO);
}

/// Presses the button with this name on the screen being shown, as a mouse would.
fn click(app: &mut App, name: &str) {
    click_beside(app, name, 0.0);
}

/// Presses what is before this text.
fn click_left_of(app: &mut App, name: &str) {
    click_beside(app, name, -40.0);
}

/// `across` is counted from the left end of the text; 0 is the middle of the text.
fn click_beside(app: &mut App, name: &str, across: f32) {
    // Tall enough to show every setting without scrolling.
    let size = iced::Size::new(1000.0, 1800.0);
    let mut screen =
        iced_test::Simulator::with_size(iced::Settings::default(), size, crate::screens::view(app));
    let found = screen.find(name).unwrap_or_else(|e| panic!("no button \"{name}\": {e}"));
    let area = found.bounds();
    let x = if across == 0.0 { area.center_x() } else { area.x + across };
    screen.point_at(iced::Point::new(x, area.center_y()));
    let _ = screen.simulate(iced_test::simulator::click());
    for message in screen.into_messages().collect::<Vec<_>>() {
        let _ = app.update(message);
    }
}

#[test]
fn keyboard_settings_are_saved_and_noticed_words_are_learned() {
    let dir = std::env::temp_dir().join(format!("lexidrift-keyboard-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    let _ = app.update(Message::Set(Setting::Language("en".to_owned())));
    click(&mut app, "Fix my typing in other programs");
    for (name, mode) in [("Off", KeyboardMode::Off), ("Learning", KeyboardMode::Learning)] {
        click(&mut app, name);
        assert_eq!(app.store.as_ref().unwrap().load_keyboard().mode, mode);
    }
    // As the icon by the clock does.
    let _ = app.update(Message::Home);
    let _ = app.update(Message::Keyboard(KeyboardChange::Mode(KeyboardMode::Both)));
    let _ = app.update(Message::OpenKeyboard);
    let Screen::Keyboard(screen) = &app.screen else { panic!("the options should be open") };
    assert_eq!(screen.settings.mode, KeyboardMode::Both);
    assert_eq!(app.store.as_ref().unwrap().load_keyboard().mode, KeyboardMode::Both);
    let _ = app.update(Message::Keyboard(KeyboardChange::Mode(KeyboardMode::Assistive)));
    for on in [false, true] {
        let about = app.words().text(id::KEYBOARD_SUGGEST_ABOUT);
        click_left_of(&mut app, about);
        assert_eq!(app.store.as_ref().unwrap().load_keyboard().suggest, on);
    }
    let _ = app.update(Message::Keyboard(KeyboardChange::Program("Code".to_owned())));
    send(&mut app, Instant::now(), Key::Character("m".into()), key::Code::KeyM, true);
    click(&mut app, "Add");
    assert_eq!(app.store.as_ref().unwrap().load_keyboard().off_in, ["code.exe"]);
    click(&mut app, "Remove");
    assert!(app.store.as_ref().unwrap().load_keyboard().off_in.is_empty());
    send(&mut app, Instant::now(), Key::Named(key::Named::Escape), key::Code::Escape, true);
    assert!(matches!(app.screen, Screen::Home));

    let mut noticed = Noticed::default();
    (1..=5).for_each(|day| noticed.add("en", "becuse".to_owned(), "because".to_owned(), day));
    std::fs::write(dir.join("noticed.json"), serde_json::to_string(&noticed).unwrap()).unwrap();
    let again = App::new(dir.clone());
    assert_eq!(again.keyboards[0].words[0].word, "because");
    drop((app, again));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn opening_a_menu_pauses_the_line_and_escape_closes_only_the_menu() {
    let dir = std::env::temp_dir().join(format!("lexidrift-menu-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    let _ = app.update(Message::Set(Setting::Cue(Some(Cue::See))));
    let _ = app.update(Message::Start);
    let _ = app.update(Message::Menu(Menu::Theme));
    let Screen::Typing(round) = &app.screen else { panic!("a round should be running") };
    assert!(round.paused);
    send(&mut app, Instant::now(), Key::Named(key::Named::Escape), key::Code::Escape, true);
    assert_eq!(app.menu, None);
    assert!(matches!(app.screen, Screen::Typing(_)), "the round goes on");
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_button_for_looks_and_moving_around_works() {
    let dir = std::env::temp_dir().join(format!("lexidrift-click-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    let _ = app.update(Message::Set(Setting::Language("en".to_owned())));
    click(&mut app, "Coral");
    assert_eq!(app.menu, Some(Menu::Theme));
    for (name, mode) in
        [("Dark", ModeChoice::Dark), ("Same as Windows", ModeChoice::System), ("Light", ModeChoice::Light)]
    {
        click(&mut app, name);
        assert_eq!(app.settings.mode, mode);
    }
    for accent in Accent::ALL.into_iter().rev() {
        let name =
            if accent == Accent::Contrast { "High Contrast".to_owned() } else { format!("{accent:?}") };
        click(&mut app, &name);
        assert_eq!(app.settings.accent, accent);
    }
    click(&mut app, "EN");
    click(&mut app, "العربية");
    assert_eq!((app.settings.language.as_str(), app.menu), ("ar", None));
    click(&mut app, "ابدأ");
    let _ = app.update(Message::Home);
    click(&mut app, "AR");
    click(&mut app, "Português (Brasil)");
    click(&mut app, "PT");
    click(&mut app, "English");
    click(&mut app, "My mistake map (M)");
    assert!(matches!(app.screen, Screen::Map(_)));
    click(&mut app, "Home");
    assert!(matches!(app.screen, Screen::Home));
    for open in [Message::OpenKeyboard, Message::Map(Period::AllTime)] {
        let _ = app.update(open);
        let title = if matches!(app.screen, Screen::Map(_)) { "My mistake map" } else { "Options" };
        click_left_of(&mut app, title);
        assert!(matches!(app.screen, Screen::Home), "the arrow before {title}");
    }
    click(&mut app, "Start");
    assert!(matches!(app.screen, Screen::Typing(_)) || app.notice.is_some());
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

struct Few;

impl lexidrift_core::correct::Dictionary for Few {
    fn knows(&self, word: &str) -> bool {
        ["the", "how", "hoe", "receive", "a", "letter", "from", "then", "than"].contains(&word)
    }

    fn suggest(&self, word: &str) -> Option<String> {
        (word == "recieve").then(|| "receive".to_owned())
    }
}

/// Types as a person does: `<` is Backspace and `>` is Tab.
fn pad_types(app: &mut App, keys: &str) -> String {
    use iced::widget::text_editor::{Action, Edit};
    for c in keys.chars() {
        let change = match c {
            ' ' => PadChange::Space,
            '<' => PadChange::Backspace,
            '>' => PadChange::Tab,
            c => PadChange::Edit(Action::Edit(Edit::Insert(c))),
        };
        let _ = app.update(Message::Pad(change));
    }
    let Screen::Pad(pad) = &app.screen else { panic!("the pad should be open") };
    pad.text.text().trim_end_matches('\n').to_owned()
}

/// Only the habits and suggestions. Fixing common typos is off.
fn with_pad(dir: &std::path::Path) -> App {
    let mut app = App::new(dir.to_owned());
    let _ = app.update(Message::Set(Setting::Language("en".to_owned())));
    app.word_lists.insert("en".to_owned(), Some(Box::new(Few)));
    let teh = lexidrift_core::profile::WordFix {
        typed: "teh".to_owned(),
        word: "the".to_owned(),
        count: 5,
        confidence: 0.7,
    };
    app.keyboards = vec![KeyboardProfile {
        layout: "en-us-qwerty".to_owned(),
        lang: "en".to_owned(),
        lines: 1,
        words: vec![teh],
        letters: vec![],
        waiting: vec![],
        test: None,
    }];
    let _ = app.update(Message::OpenKeyboard);
    click_left_of(&mut app, app_text(id::KEYBOARD_TYPOS_ABOUT));
    click(&mut app, "Try it");
    app
}

#[test]
fn everyday_typing_stands_beside_the_rounds() {
    let dir = std::env::temp_dir().join(format!("lexidrift-everyday-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    let open = |app: &mut App| {
        let _ = app.update(Message::Show(Show::All(PAGE)));
    };
    open(&mut app);
    let Screen::Reports(list) = &app.screen else { unreachable!() };
    assert!(list.everyday.is_none());

    let today = jiff::Zoned::now().date().to_string();
    let counts = |words, misspelled| serde_json::json!({ "words": words, "characters": words * 5, "typing_ms": 60_000, "misspelled": misspelled });
    let usage = serde_json::json!({ "days": { "2020-01-01": { "ar": counts(20, 2) }, today: { "en": counts(40, 3) } } });
    std::fs::write(dir.join("usage.json"), usage.to_string()).unwrap();
    let mut kept = Noticed::default();
    kept.add("en", "recieve".into(), "receive".into(), 1);
    std::fs::write(dir.join("misspelled.json"), serde_json::to_string(&kept).unwrap()).unwrap();
    let store = app.store.as_ref().unwrap();
    assert_eq!(store.load_speed().total(Part::Start).count(), 1, "the start is timed");
    let mut speed = Speed::default();
    (0..3).for_each(|_| speed.add("2026-12-29", Part::Model, std::time::Duration::from_micros(700)));
    store.add_speed(&speed).unwrap();
    open(&mut app);
    let mut screen = iced_test::simulator(crate::screens::view(&app));
    for text in [
        "Speed: 40 words, 200 characters a minute",
        "Speed: 30 words, 150 characters a minute",
        "Misspelled: 5",
        "The model, for one word",
        "usually under 1 ms, nearly always under 1 ms (3)",
        "recieve \u{2192} receive (1)",
    ] {
        assert!(screen.find(text).is_ok(), "{text}");
    }
    drop(screen);

    app.learn();
    assert!(app.keyboards.is_empty(), "nothing is corrected with a guess");
    let _ = app.update(Message::Keyboard(KeyboardChange::KeepMisspelled));
    assert!(app.store.as_ref().unwrap().load_keyboard().keep_misspelled);
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn deleting_asks_first_and_leaves_the_rounds() {
    let dir = std::env::temp_dir().join(format!("lexidrift-forget-{}", std::process::id()));
    let mut noticed = Noticed::default();
    (1..=5).for_each(|day| noticed.add("en", "becuse".into(), "because".into(), day));
    std::fs::create_dir_all(dir.join("sessions")).unwrap();
    let collected = ["noticed.json", "misspelled.json", "usage.json", "speed.json", "feedback.jsonl"];
    for name in collected {
        std::fs::write(dir.join(name), serde_json::to_string(&noticed).unwrap()).unwrap();
    }
    std::fs::write(dir.join("sessions").join("kept.txt"), "a round").unwrap();
    std::fs::create_dir_all(dir.join("model").join("1")).unwrap();
    let mut app = App::new(dir.clone());
    let there = || collected.iter().filter(|name| dir.join(name).exists()).count();
    let fixes = || std::fs::read_to_string(dir.join("profile.json")).unwrap().contains("becuse");
    assert!(fixes());

    let _ = app.update(Message::OpenKeyboard);
    let _ = app.update(Message::Keyboard(KeyboardChange::Mode(KeyboardMode::Both)));
    click(&mut app, app_text(id::DATA_DELETE));
    assert_eq!(there(), collected.len(), "it only asks");
    click(&mut app, app_text(id::DATA_KEEP));
    assert_eq!(there(), collected.len());
    click(&mut app, app_text(id::DATA_DELETE));
    click(&mut app, app_text(id::DATA_DELETE_YES));
    assert_eq!(there(), 0);
    assert!(!dir.join("model").exists(), "what was refined on it knows it too");
    assert!(!fixes() && app.keyboards.is_empty(), "the corrections that came from it are gone too");
    assert!(dir.join("sessions").join("kept.txt").exists());
    assert_eq!(app.store.as_ref().unwrap().load_keyboard().mode, KeyboardMode::Both);
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_pad_does_what_the_keyboard_does_and_says_why() {
    use lexidrift_core::correct::Reason;
    let dir = std::env::temp_dir().join(format!("lexidrift-pad-{}", std::process::id()));
    let mut app = with_pad(&dir);
    assert_eq!(pad_types(&mut app, "hoe Teh "), "hoe The ");
    assert_eq!(pad_types(&mut app, "<"), "hoe Teh ", "Backspace brings it back");
    assert_eq!(pad_types(&mut app, "recieve "), "hoe Teh recieve ");
    assert_eq!(pad_types(&mut app, ">"), "hoe Teh receive ", "Tab takes it");
    let Screen::Pad(pad) = &app.screen else { unreachable!() };
    let log: Vec<_> = pad.log.iter().rev().map(|l| (l.typed.as_str(), l.did, l.reason)).collect();
    let expected = [
        ("hoe", Did::LeftAlone, Some(Reason::RealWord)),
        ("Teh", Did::Fixed, Some(Reason::OwnMistake)),
        ("The", Did::Undone, None),
        ("recieve", Did::Offered, Some(Reason::WordList)),
        ("recieve", Did::Taken, None),
    ];
    assert_eq!(log, expected);

    click(&mut app, "Clear");
    click(&mut app, "Learning");
    click_left_of(&mut app, app_text(id::KEYBOARD_SUGGEST_ABOUT));
    assert_eq!(pad_types(&mut app, "teh <<<<the "), "the ");
    let Screen::Pad(pad) = &app.screen else { unreachable!() };
    assert!(pad.log.iter().any(|l| l.did == Did::Noticed && l.typed == "teh"));
    assert!(!dir.join("noticed.json").exists(), "nothing is saved");
    let saved = app.store.as_ref().unwrap().load_keyboard();
    assert_eq!((saved.mode, saved.suggest), (KeyboardMode::Assistive, true), "the options stay as they were");

    send(&mut app, Instant::now(), Key::Named(key::Named::Escape), key::Code::Escape, true);
    assert!(matches!(app.screen, Screen::Keyboard(_)));
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

fn app_text(text: Text) -> &'static str {
    Translator::new("en").text(text)
}

#[test]
fn common_typos_are_fixed_unless_that_is_switched_off() {
    use lexidrift_core::correct::Reason;
    let dir = std::env::temp_dir().join(format!("lexidrift-typos-{}", std::process::id()));
    let mut app = with_pad(&dir);
    assert_eq!(pad_types(&mut app, "a letter frmo "), "a letter frmo ");
    let _ = app.update(Message::OpenKeyboard);
    click_left_of(&mut app, app_text(id::KEYBOARD_TYPOS_ABOUT));
    assert!(app.store.as_ref().unwrap().load_keyboard().fix_typos);
    click(&mut app, "Try it");
    assert_eq!(pad_types(&mut app, "a letter frmo "), "a letter from ");
    let Screen::Pad(pad) = &app.screen else { unreachable!() };
    assert_eq!((pad.log[0].did, pad.log[0].reason), (Did::Fixed, Some(Reason::CommonTypo)));
    assert_eq!(pad_types(&mut app, "<"), "a letter frmo ", "Backspace brings it back");
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_model_is_off_until_it_is_chosen() {
    use lexidrift_core::correct::Reason;
    let dir = std::env::temp_dir().join(format!("lexidrift-model-switch-{}", std::process::id()));
    let mut app = with_pad(&dir);
    assert!(app.model.is_none());
    assert_eq!(pad_types(&mut app, "a letter frmo "), "a letter frmo ");
    let _ = app.update(Message::OpenKeyboard);
    click(&mut app, app_text(id::MODEL_ML));
    assert!(app.model.is_some(), "{:?}", app.notice);
    let saved = app.store.as_ref().unwrap().load_keyboard();
    assert!(saved.use_model && !saved.keep_sentences);
    click(&mut app, "Try it");
    assert_eq!(pad_types(&mut app, "a letter frmo "), "a letter from ");
    let Screen::Pad(pad) = &app.screen else { unreachable!() };
    assert_eq!(pad.log[0].reason, Some(Reason::Model));
    click(&mut app, "Clear");
    assert_eq!(
        pad_types(&mut app, "my brother is taller then "),
        "my brother is taller then ",
        "only suggested"
    );
    let Screen::Pad(pad) = &app.screen else { unreachable!() };
    let log = &pad.log[0];
    assert_eq!((log.word.as_deref(), log.did, log.reason), (Some("than"), Did::Offered, Some(Reason::Model)));
    assert_eq!(pad_types(&mut app, ">"), "my brother is taller than ", "Tab takes it");
    let _ = app.update(Message::OpenKeyboard);
    click_left_of(&mut app, app_text(id::MODEL_SENTENCES_ABOUT));
    click(&mut app, app_text(id::MODEL_HABITS));
    assert!(app.model.is_none());
    let saved = app.store.as_ref().unwrap().load_keyboard();
    assert!(!saved.use_model && saved.keep_sentences);
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_pad_hears_the_keys_it_needs() {
    let dir = std::env::temp_dir().join(format!("lexidrift-pad-keys-{}", std::process::id()));
    let mut app = with_pad(&dir);
    let messages: Vec<Message> = {
        let mut screen = iced_test::simulator(crate::screens::view(&app));
        screen.click(iced::widget::Id::new(PAD)).unwrap();
        let _ = screen.typewrite("teh");
        for key in [key::Named::Space, key::Named::Tab, key::Named::Backspace] {
            let _ = screen.tap_key(key);
        }
        screen.into_messages().collect()
    };
    let heard = |wanted: fn(&PadChange) -> bool| {
        messages.iter().filter(|m| matches!(m, Message::Pad(change) if wanted(change))).count()
    };
    assert_eq!(heard(|c| matches!(c, PadChange::Space)), 1);
    assert_eq!(heard(|c| matches!(c, PadChange::Tab)), 1);
    assert_eq!(heard(|c| matches!(c, PadChange::Backspace)), 1);
    for message in messages {
        let _ = app.update(message);
    }
    let Screen::Pad(pad) = &app.screen else { panic!("the pad should be open") };
    assert!(pad.log.iter().any(|l| l.typed == "teh" && l.did == Did::Fixed));
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn places_open_from_outside_and_keep_a_round() {
    let dir = std::env::temp_dir().join(format!("lexidrift-places-{}", std::process::id()));
    let mut app = App::new(dir.clone());
    assert!(app.settings.close_to_tray, "closing hides the window unless switched off");
    let _ = app.update(Message::Set(Setting::Cue(Some(Cue::See))));
    let _ = app.update(Message::Go(Place::Practice));
    let Screen::Typing(round) = &mut app.screen else { panic!("a round should start") };
    round.index = 1;
    let _ = app.update(Message::Go(Place::Practice));
    assert!(
        matches!(&app.screen, Screen::Typing(round) if round.index == 1),
        "it goes on with the same round"
    );
    let _ = app.update(Message::Go(Place::Map));
    assert!(matches!(app.screen, Screen::Map(_)));
    let _ = app.update(Message::Go(Place::Pad));
    assert!(matches!(app.screen, Screen::Pad(_)));
    let _ = app.update(Message::Go(Place::Options));
    assert!(matches!(app.screen, Screen::Keyboard(_)));
    let _ = app.update(Message::Set(Setting::CloseToTray(false)));
    assert!(!App::new(dir.clone()).settings.close_to_tray, "the choice is kept");
    std::fs::remove_dir_all(dir).unwrap();
}
