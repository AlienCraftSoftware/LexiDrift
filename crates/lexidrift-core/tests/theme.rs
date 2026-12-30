use lexidrift_core::theme::{Accent, Mode, ModeChoice, Rgb, Theme, contrast};

#[test]
fn every_theme_is_readable() {
    for theme in Theme::all() {
        let t = theme.tokens();
        for (what, front, back, least) in [
            ("text on the page", t.text, t.page, 7.0),
            ("text where you type", t.text, t.input, 7.0),
            ("text on a button", t.text, t.button, 7.0),
            ("text on a button under the mouse", t.text, t.button_hover, 7.0),
            ("text on the hottest key", t.text, t.hot_key, 4.5),
            ("typed text", t.strong, t.input, 7.0),
            ("headings", t.strong, t.page, 7.0),
            ("text on the main button", t.on_accent, t.accent, 4.5),
            ("text on the main button under the mouse", t.on_accent, t.accent_hover, 4.5),
            ("text on whatever is chosen", t.text, t.accent_soft, 7.0),
            ("the edge of whatever is chosen", t.accent, t.page, 3.0),
            ("small text", t.muted, t.page, 4.5),
            ("good news", t.good, t.page, 4.5),
            ("a warning", t.warn, t.page, 4.5),
            ("a mistake", t.bad, t.page, 4.5),
            ("a line over the keys", t.bad, t.button, 4.5),
            ("an edge on the page", t.border, t.page, 3.0),
            ("an edge of the typing box", t.border, t.input, 3.0),
            ("an edge of a button", t.border, t.button, 3.0),
            ("a hot key next to a calm one", t.hot_key, t.button, 1.5),
        ] {
            let ratio = contrast(front, back);
            assert!(ratio >= least, "{theme:?}: {what} is {ratio:.2}, needs {least}");
        }
    }
}

#[test]
fn no_two_themes_look_the_same() {
    let all: Vec<_> = Theme::all().map(Theme::tokens).collect();
    assert_eq!(all.len(), 18);
    for (i, a) in all.iter().enumerate() {
        assert!(!all[i + 1..].contains(a));
    }
}

/// WCAG's highest level, AAA, for every word on the screen, small or in colour.
#[test]
fn high_contrast_is_stricter_than_the_rest() {
    for mode in [Mode::Light, Mode::Dark] {
        let t = Theme { mode, accent: Accent::Contrast }.tokens();
        for back in [t.page, t.input, t.button] {
            for ink in [t.text, t.muted, t.border] {
                assert!(contrast(ink, back) > 20.9, "{mode:?}: only black and white");
            }
            for ink in [t.good, t.warn, t.bad, t.accent, t.strong] {
                assert!(contrast(ink, back) >= 7.0, "{mode:?}: {ink:?}");
            }
        }
        for (ink, back) in [
            (t.on_accent, t.accent),
            (t.on_accent, t.accent_hover),
            (t.text, t.accent_soft),
            (t.text, t.button_hover),
            (t.text, t.hot_key),
        ] {
            assert!(contrast(ink, back) >= 7.0, "{mode:?}: {ink:?} on {back:?}");
        }
        assert_eq!(t.edge, 2);
    }
}

#[test]
fn coral_is_the_standard_and_exactly_the_brand() {
    let brand = |mode| {
        let t = Theme { mode, accent: Accent::default() }.tokens();
        [t.page, t.button, t.text, t.accent, t.on_accent, t.accent_soft]
    };
    let hex = |colours: [u32; 6]| colours.map(Rgb::hex);
    assert_eq!(brand(Mode::Light), hex([0xf7f3ec, 0xefe9df, 0x1e1b18, 0xb83b1e, 0xfffdf9, 0xf7ddd5]));
    assert_eq!(brand(Mode::Dark), hex([0x141312, 0x1e1c1a, 0xefeae2, 0xff886b, 0x19110e, 0x3a211b]));
}

#[test]
fn the_computers_mode_counts_only_when_asked_for() {
    assert_eq!(ModeChoice::System.resolve(Mode::Dark), Mode::Dark);
    assert_eq!(ModeChoice::Light.resolve(Mode::Dark), Mode::Light);
    assert_eq!(ModeChoice::Dark.resolve(Mode::Light), Mode::Dark);
}

#[test]
fn choices_are_saved_as_plain_words() {
    assert_eq!(serde_json::to_string(&ModeChoice::System).unwrap(), "\"system\"");
    for accent in Accent::ALL {
        let word = serde_json::to_string(&accent).unwrap();
        assert_eq!(serde_json::from_str::<Accent>(&word).unwrap(), accent);
    }
}
