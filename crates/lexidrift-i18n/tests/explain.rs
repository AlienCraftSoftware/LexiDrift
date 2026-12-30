use lexidrift_core::analyze::{Mistake, MistakeKind};
use lexidrift_core::layout::Layout;
use lexidrift_core::map::{Clue, build};
use lexidrift_i18n::explain::term_id;
use lexidrift_i18n::{Translator, set_region};

fn mistake(
    kind: MistakeKind,
    word: &str,
    typed: &str,
    expected: &str,
    offset: Option<(f32, f32)>,
) -> Mistake {
    Mistake {
        kind,
        word: word.into(),
        typed_word: None,
        typed: typed.into(),
        expected: expected.into(),
        offset,
        corrected: false,
        at: 0,
        position: 0,
    }
}

#[test]
fn mistakes_are_explained_in_plain_words() {
    set_region("en-US");
    let say = |language, m: &Mistake| Translator::new(language).mistake(m);
    let swapped = mistake(MistakeKind::Swapped, "the", "eh", "he", None);
    assert_eq!(say("en", &swapped), "In \"the\": typed \"eh\" for \"he\" (swapped)");
    let wrong = mistake(MistakeKind::Wrong, "big", "d", "b", Some((-2.5, -1.0)));
    assert_eq!(say("en", &wrong), "In \"big\": typed \"d\" for \"b\" (2.5 keys left, 1 key up)");
    let missed = mistake(MistakeKind::Missed, "a", "", " ", None);
    assert_eq!(say("en", &missed), "In \"a\": missed a space");

    let arabic = say("ar", &wrong);
    assert!(arabic.contains("كتبت") && arabic.contains("يسارًا") && arabic.contains("مفتاح"), "{arabic}");
}

#[test]
fn clues_make_one_list() {
    let en = Translator::new("en");
    assert_eq!(en.clues(&[]), None);
    let both = en.clues(&[Clue::NextKey, Clue::LooksAlike]).unwrap();
    assert_eq!(both, "keys are side by side, letters look alike");
    // Without the mark at the start, the two clues change places on the screen.
    let arabic = Translator::new("ar").clues(&[Clue::NextKey, Clue::LooksAlike]).unwrap();
    assert!(arabic.starts_with('\u{200F}'), "{arabic:?}");
}

#[test]
fn everything_the_core_compares_has_a_translation() {
    let map = build(&[], &Layout::built_in()[0]);
    assert!(!map.comparisons.is_empty());
    for c in &map.comparisons {
        for name in [c.about, c.first.name, c.second.name] {
            assert!(term_id(name).is_some(), "no text for {name:?}");
        }
    }
}
