use super::*;
use iced::keyboard::{self, Key, Location, Modifiers, key, key::Physical};
use lexidrift_core::analyze::MistakeKind;
use lexidrift_core::keyboard::{KeyboardMode, Noticed};
use std::time::Duration;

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

    let Screen::Results(lines) = &app.screen else { panic!("the round should be over") };
    assert_eq!(lines[0].trial.typed, "do od od");
    let mistakes = &lines[0].analysis.mistakes;
    assert_eq!(mistakes.len(), 1);
    assert_eq!((mistakes[0].kind, mistakes[0].word.as_str()), (MistakeKind::Swapped, "do"));
    assert_eq!(lines[0].analysis.intervals_ms(), vec![150.0; 7]);

    let mut again = App::new(dir.clone());
    assert_eq!(again.notice, None);
    assert_eq!(again.done.len(), 1);
    assert_eq!(again.done[0].trial, lines[0].trial);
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
    // Tall enough to show every setting without scrolling.
    let size = iced::Size::new(1000.0, 1400.0);
    let mut screen =
        iced_test::Simulator::with_size(iced::Settings::default(), size, crate::screens::view(app));
    screen.click(name).unwrap_or_else(|e| panic!("no button \"{name}\": {e}"));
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
    for (name, mode) in [("Suggest", KeyboardMode::Suggest), ("Learning", KeyboardMode::Learning)] {
        click(&mut app, name);
        assert_eq!(app.store.as_ref().unwrap().load_keyboard().mode, mode);
    }
    click(&mut app, "Do not suggest");
    assert!(!app.store.as_ref().unwrap().load_keyboard().spelling);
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
    click(&mut app, "English");
    click(&mut app, "العربية");
    assert_eq!((app.settings.language.as_str(), app.menu), ("ar", None));
    click(&mut app, "ابدأ");
    let _ = app.update(Message::Home);
    click(&mut app, "العربية");
    click(&mut app, "English");
    click(&mut app, "My mistake map (M)");
    assert!(matches!(app.screen, Screen::Map(_)));
    click(&mut app, "Home");
    assert!(matches!(app.screen, Screen::Home));
    click(&mut app, "Start");
    assert!(matches!(app.screen, Screen::Typing(_)) || app.notice.is_some());
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}
