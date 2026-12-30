use lexidrift_core::analyze::{Analysis, MistakeKind, analyze};
use lexidrift_core::correct::{Corrector, Dictionary};
use lexidrift_core::feedback::Correction;
use lexidrift_core::keyboard::{KeyboardMode, KeyboardSettings, Noticed};
use lexidrift_core::layout::Layout;
use lexidrift_core::live::{Act, Answer, By, Change, Help, LOOK_BACK, Live, Model, Question};
use lexidrift_core::map::Entry;
use lexidrift_core::profile::{KeyboardProfile, LetterHabit, Profile, Why, WordFix, learn};
use lexidrift_core::record::Trial;
use lexidrift_core::text::{as_heard, library};
use std::collections::BTreeSet;

mod typist;
use typist::{Habits, session};

struct Words(BTreeSet<String>);

impl Dictionary for Words {
    fn knows(&self, word: &str) -> bool {
        self.0.contains(word)
    }
}

fn words(list: &str) -> Words {
    Words(list.split_whitespace().map(str::to_owned).collect())
}

/// Every word in the practice texts, and some real words that are close to them.
fn practice_words() -> Words {
    let library = library("en").unwrap();
    let mut all = words("dread dad dig dog dug din dark");
    all.0.extend(library.words.iter().map(|w| w.to_lowercase()));
    for line in library.paragraphs {
        all.0.extend(as_heard(line).split(' ').map(str::to_owned));
    }
    all
}

fn profile() -> KeyboardProfile {
    let fix = |typed: &str, word: &str| WordFix {
        typed: typed.into(),
        word: word.into(),
        count: 9,
        confidence: 0.7,
    };
    let habit = |kind, expected: &str, typed: &str| LetterHabit {
        kind,
        expected: expected.into(),
        typed: typed.into(),
        count: 9,
        rate: 0.1,
    };
    KeyboardProfile {
        layout: "en-us-qwerty".into(),
        lang: "en".into(),
        lines: 9,
        words: vec![fix("teh", "the"), fix("form", "from")],
        letters: vec![
            habit(MistakeKind::Wrong, "b", "d"),
            habit(MistakeKind::Missed, "a", ""),
            habit(MistakeKind::Doubled, "", "o"),
        ],
        waiting: vec![],
        test: None,
    }
}

const REAL: &str = "the form from because dread bread did bid bad dog London";

fn correct(text: &str) -> String {
    let (profile, dictionary) = (profile(), words(REAL));
    Corrector::new(&profile, &dictionary).text(text).text
}

#[test]
fn keeps_capitals_punctuation_and_spacing() {
    assert_eq!(correct("Teh dog,  (teh)\nTEH teh!\n"), "The dog,  (the)\nTHE the!\n");
}

#[test]
fn a_letter_habit_corrects_a_word_never_practised() {
    assert_eq!(correct("decause becuse doog"), "because because dog");
}

#[test]
fn leaves_alone_what_could_be_right() {
    // Real words, even one the profile wrongly wants to change.
    assert_eq!(correct("dread form london"), "dread form london");
    // Names, addresses, codes, and unknown words that no habit explains.
    assert_eq!(correct("Decause teh@post.org teh2 xyzzy"), "Decause teh@post.org teh2 xyzzy");
}

#[test]
fn two_words_that_fit_mean_no_guess() {
    let (profile, dictionary) = (profile(), words("bidd didb"));
    let corrector = Corrector::new(&profile, &dictionary);
    assert_eq!(corrector.word("didd"), None);
}

fn change(remove: &str, insert: &str) -> Option<Change> {
    Some(Change { remove: remove.into(), insert: insert.into() })
}

#[test]
fn space_fixes_the_word_before_the_cursor_and_backspace_brings_it_back() {
    let (profile, dictionary) = (profile(), words(REAL));
    let corrector = Corrector::new(&profile, &dictionary);
    let mut live = Live::default();
    let fix = live.space(&corrector, "see (Teh", None);
    assert_eq!(fix, change("(Teh", "(The "));
    live.fixed(fix.unwrap());
    assert_eq!(live.backspace("see (The "), change("(The ", "(Teh "));
    assert_eq!(live.backspace("elsewhere "), None, "the cursor went somewhere else");
    live.undone();
    assert_eq!(live.space(&corrector, "see (Teh", None), None, "a refused fix does not come back");
    assert_eq!(live.space(&corrector, "teh", None), change("teh", "the "));
}

#[test]
fn live_typing_is_left_alone_when_unsure() {
    let (profile, dictionary) = (profile(), words(REAL));
    let corrector = Corrector::new(&profile, &dictionary);
    let mut live = Live::default();
    assert_eq!(live.space(&corrector, "teh", Some('m')), None, "inside a word");
    assert_eq!(live.space(&corrector, "teh", Some('.')), change("teh", "the "));
    for before in ["", "teh ", "the", &"b".repeat(LOOK_BACK)] {
        assert_eq!(live.space(&corrector, before, None), None, "{before}");
    }
    live.fixed(change("teh", "the ").unwrap());
    live.moved_on();
    assert_eq!(live.backspace("the "), None, "Backspace only undoes a fix made just before");
}

#[test]
fn an_offered_fix_waits_for_a_yes() {
    let mut live = Live::default();
    live.offer(change("teh", "the ").unwrap());
    assert_eq!(live.accept("see teh "), change("teh ", "the "));
    live.fixed(live.accept("see teh ").unwrap());
    assert_eq!(live.backspace("see the "), change("the ", "teh "));
    live.offer(change("teh", "the ").unwrap());
    live.moved_on();
    assert_eq!(live.accept("see teh "), None);
}

struct Speller;

impl Dictionary for Speller {
    fn knows(&self, word: &str) -> bool {
        words(REAL).knows(word)
    }

    fn suggest(&self, _: &str) -> Option<String> {
        Some("bread".to_owned())
    }
}

#[test]
fn spelling_is_offered_for_lower_case_words_only() {
    let live = Live::default();
    assert_eq!(live.spelling(&Speller, "the (braed,", None), change("(braed,", "(bread, "));
    for before in ["the", "Braed", "br", "a@b.org", "xy1z", ""] {
        assert_eq!(live.spelling(&Speller, before, None), None, "{before}");
    }
}

/// What is noticed when `first` is erased and `then` stands there at the next Space.
fn notice(first: &str, then: &str) -> Option<(String, String)> {
    let mut live = Live::default();
    live.erasing(first);
    live.erasing("the first Backspace counts");
    live.noticed(&words(REAL), then)
}

#[test]
fn notices_a_word_the_person_fixes_and_nothing_else() {
    let teh = Some(("teh".to_owned(), "the".to_owned()));
    assert_eq!(notice("see teh ", "see the"), teh);
    assert_eq!(notice("see Teh", "see The"), teh);
    assert_eq!(notice("see becuse ", "see because").unwrap().0, "becuse");
    for (first, then) in [
        ("see beca", "see because"), // Half a word.
        ("see did ", "see bid"),     // A real word: the person changed their mind.
        ("see xyzzy ", "see bread"), // Too different.
        ("see teh ", "buy the"),     // Somewhere else.
        ("see teh ", "see tge"),     // Still wrong.
        ("pin 1234 ", "pin 1243"),
    ] {
        assert_eq!(notice(first, then), None, "{first} -> {then}");
    }
}

#[test]
fn noticed_words_count_like_rounds() {
    let layout = Layout::built_in().into_iter().find(|l| l.lang == "en").unwrap();
    let mut noticed = Noticed::default();
    let dictionary = words(REAL);
    let fixes = |noticed: &Noticed| learn(&[], &noticed.words, &layout, Some(&dictionary)).words.len();
    for day in [1, 1, 1, 1] {
        noticed.add("en", "teh".into(), "the".into(), day);
    }
    noticed.add("ar", "becuse".into(), "because".into(), 1);
    assert_eq!(fixes(&noticed), 0, "one day is not a habit");
    noticed.add("en", "teh".into(), "the".into(), 2);
    assert_eq!((noticed.words[0].count, noticed.words[0].days), (5, 2));
    assert_eq!(fixes(&noticed), 1);
}

#[test]
fn keyboard_settings_are_careful() {
    assert_eq!(KeyboardSettings::read(None).mode, KeyboardMode::Assistive);
    assert_eq!(KeyboardSettings::read(Some("{ damaged")).mode, KeyboardMode::Off);
    let old = KeyboardSettings::read(Some(r#"{"mode":"suggest","spelling":false,"off_in":["code.exe"]}"#));
    assert_eq!((old.mode, old.off_in.len()), (KeyboardMode::Off, 1), "suggesting was a mode once");
    let mut settings = KeyboardSettings::default();
    assert!(settings.turn_off_in(" Code ") && settings.turn_off_in("code.exe"));
    assert!(!settings.turn_off_in("C:\\x.exe") && !settings.turn_off_in(" "));
    assert_eq!(settings.off_in, ["code.exe"]);
    assert_eq!(settings.mode_in("Code.exe"), KeyboardMode::Off);
    assert_eq!(settings.mode_in("notepad.exe"), KeyboardMode::Assistive);
    let json = serde_json::to_string(&settings).unwrap();
    assert_eq!(KeyboardSettings::read(Some(&json)), settings);
}

/// Learns from lines typed by a made-up person.
fn learned(habits: &Habits, rounds: u32, dictionary: Option<&dyn Dictionary>) -> KeyboardProfile {
    let layout = Layout::built_in().into_iter().find(|l| l.lang == "en").unwrap();
    let typed: Vec<(Trial, Analysis)> = session(&layout, habits, rounds, 1)
        .into_iter()
        .map(|t| {
            let analysis = analyze(&t, &layout);
            (t, analysis)
        })
        .collect();
    let entries: Vec<Entry> = typed
        .iter()
        .map(|(trial, analysis)| Entry { session: 1, round: trial.round, trial, analysis })
        .collect();
    learn(&entries, &[], &layout, dictionary)
}

#[test]
fn learns_habits_and_corrects_typing_it_has_not_seen() {
    let dictionary = practice_words();
    let profile = learned(&Habits::example(), 90, Some(&dictionary));
    assert!(profile.words.iter().any(|w| w.typed == "teh" && w.word == "the"), "{:?}", profile.words);
    assert!(profile.letters.iter().any(|l| l.expected == "b" && l.typed == "d"), "{:?}", profile.letters);
    let real = profile.waiting.iter().find(|w| w.typed == "dread").unwrap();
    assert_eq!((real.word.as_str(), real.why), ("bread", Why::RealWord));

    let test = profile.test.unwrap();
    println!("{test:?}");
    assert_eq!(test.spoiled, 0);
    assert!(test.fixed_wrongly * 50 <= test.fixed, "{test:?}");
    assert!(test.fixed * 3 > test.mistakes, "{test:?}");
}

#[test]
fn careful_typing_teaches_nothing() {
    let nobody = Habits { noise: 0.0, teh: 0.0, b_as_d_when_hearing: 0.0, drops_last: 0.0 };
    let profile = learned(&nobody, 30, Some(&practice_words()));
    assert_eq!((profile.words.len(), profile.letters.len(), profile.waiting.len()), (0, 0, 0));
}

#[test]
fn random_slips_are_not_learned_as_words() {
    let noisy = Habits { noise: 0.02, teh: 0.0, b_as_d_when_hearing: 0.0, drops_last: 0.0 };
    let profile = learned(&noisy, 90, Some(&practice_words()));
    assert_eq!(profile.words, []);
    assert_eq!(profile.test.unwrap().spoiled, 0);
}

#[test]
fn one_round_or_no_word_list_is_not_enough() {
    let one = learned(&Habits::example(), 1, Some(&practice_words()));
    assert_eq!((one.words.len(), one.test), (0, None));
    let blind = learned(&Habits::example(), 90, None);
    assert_eq!((blind.words.len(), blind.letters.len(), blind.test), (0, 0, None));
    assert!(blind.waiting.iter().all(|w| w.why == Why::NoDictionary));
}

#[test]
fn the_file_reads_back_the_same() {
    let saved = Profile::new(vec![learned(&Habits::example(), 30, Some(&practice_words()))]);
    let json = serde_json::to_string_pretty(&saved).unwrap();
    assert_eq!(Profile::parse(&json), Ok(saved));
    assert!(Profile::parse(&json.replacen("\"schema\": 1", "\"schema\": 9", 1)).is_err());
}

/// Always answers this, and remembers what it was asked. With `?` it only suggests, `-` leaves the word, and
/// empty means that it cannot tell.
struct Says(&'static str, std::cell::RefCell<Vec<Question>>);

impl Model for Says {
    fn fix(&self, question: &Question) -> Option<Answer> {
        self.1.borrow_mut().push(question.clone());
        match self.0 {
            "" => None,
            "-" => Some(Answer::Leave),
            word if word.ends_with('?') => Some(Answer::Suggest(word.trim_end_matches('?').into())),
            word => Some(Answer::Change(word.into())),
        }
    }
}

#[test]
fn the_model_is_asked_after_the_habits_and_only_about_plain_words() {
    let (profile, dictionary) = (profile(), words(REAL));
    let space = |says, before: &str, mode| {
        let model = Says(says, Default::default());
        let (keyboard, dictionary, typos) = (Some(&profile), &dictionary, Says("", Default::default()));
        let help = Help { lang: "en", keyboard, dictionary, typos: Some(&typos), model: Some(&model) };
        let done = Live::default().on_space((mode, true), help, before, None);
        (done.act, done.by, model.1.into_inner())
    };
    let both = KeyboardMode::Both;
    let (act, by, asked) = space("bread", "see (xqz,", both);
    assert_eq!((act, by), (Act::Fix(change("(xqz,", "(bread, ").unwrap()), Some(By::Model)));
    let (lang, before, typed) = ("en".into(), "see ".into(), "xqz".into());
    assert_eq!(asked, [Question { lang, before, typed, is_word: false }]);
    let (act, by, asked) = space("bread", "Teh", both);
    let habit = (Act::Fix(change("Teh", "The ").unwrap()), Some(By::Habits));
    assert_eq!((act, by), habit, "habits come first");
    assert_eq!(asked, []);
    assert_eq!(space("bread", "Done. Xqz", both).0, Act::Fix(change("Xqz", "Bread ").unwrap()));
    assert_eq!(space("bread", "xqz", KeyboardMode::Learning).0, Act::Offer(change("xqz", "bread ").unwrap()));
    assert_eq!(space("nosuchword", "xqz", both).0, Act::Type, "the word list has to know it too");
    for before in ["see Xqz", "a@b.org", "x1", "", "...", "xqz "] {
        assert_eq!(space("bread", before, both).2, [], "{before}");
    }
    assert_eq!(space("bread", "xqz", KeyboardMode::Off).2, []);
}

#[test]
fn the_answer_of_the_model_counts_for_common_typos_too() {
    let (profile, dictionary) = (profile(), words(REAL));
    let space = |typos, says, before: &str, mode| {
        let (typo, model) = (Says("bread", Default::default()), Says(says, Default::default()));
        let (keyboard, dictionary) = (Some(&profile), &dictionary);
        let typos = if typos { Some(&typo as &dyn Model) } else { None };
        let help = Help { lang: "en", keyboard, dictionary, typos, model: Some(&model) };
        let done = Live::default().on_space((mode, true), help, before, None);
        (done.act, done.by)
    };
    let fix = |typed, word| Act::Fix(change(typed, word).unwrap());
    let both = KeyboardMode::Both;
    let offer = |word| Act::Offer(change("xqz", word).unwrap());
    assert_eq!(space(true, "bread", "teh", both), (fix("teh", "the "), Some(By::Habits)));
    assert_eq!(
        space(true, "", "xqz", both),
        (fix("xqz", "bread "), Some(By::Typos)),
        "alone when it cannot tell"
    );
    assert_eq!(space(true, "bread", "xqz", both), (fix("xqz", "bread "), Some(By::Typos)), "they agree");
    assert_eq!(space(true, "the", "xqz", both), (fix("xqz", "the "), Some(By::Model)));
    assert_eq!(space(true, "-", "xqz", both), (offer("bread "), Some(By::Typos)), "held back by the model");
    assert_eq!(space(false, "the", "xqz", both), (fix("xqz", "the "), Some(By::Model)));
    let learning = space(true, "", "xqz", KeyboardMode::Learning);
    assert_eq!(learning, (offer("bread "), Some(By::Typos)), "it changes nothing itself");
    assert_eq!(space(true, "the", "xqz", KeyboardMode::Off), (Act::Type, None));
    let old = KeyboardSettings::read(Some(r#"{"mode":"assistive"}"#));
    assert!(old.fix_typos, "on by default, also for settings from before it was there");
}

#[test]
fn what_the_model_is_not_sure_of_is_only_suggested() {
    let (profile, dictionary) = (profile(), words(REAL));
    let model = Says("bread?", Default::default());
    let space = |mode, suggest| {
        let (keyboard, dictionary) = (Some(&profile), &dictionary);
        let help = Help { lang: "en", keyboard, dictionary, typos: None, model: Some(&model) };
        let done = Live::default().on_space((mode, suggest), help, "see the", None);
        (done.act, done.by)
    };
    let offer = Act::Offer(change("the", "bread ").unwrap());
    for mode in [KeyboardMode::Learning, KeyboardMode::Assistive, KeyboardMode::Both] {
        assert_eq!(space(mode, true), (offer.clone(), Some(By::Model)));
        assert_eq!(space(mode, false), (Act::Type, None));
    }
}

/// What is saved when a fix of `teh` is taken back and `then` stands there at the next Space.
fn after_undo(mode: KeyboardMode, then: &str) -> Option<Correction> {
    let (profile, dictionary) = (profile(), words(REAL));
    let (keyboard, dictionary) = (Some(&profile), &dictionary);
    let help = Help { lang: "en", keyboard, dictionary, typos: None, model: None };
    let mut live = Live::default();
    let Act::Fix(fix) = live.on_space((mode, false), help, "see teh", None).act else { panic!("not fixed") };
    live.fixed(fix);
    assert_eq!(live.on_backspace(mode, "see the "), change("the ", "teh "));
    live.undone();
    live.on_space((mode, false), help, then, None).correction
}

#[test]
fn a_fix_that_is_taken_back_teaches_which_word_was_right() {
    let taught = |then| after_undo(KeyboardMode::Both, then);
    let right = |right: &str| {
        let (lang, before, typed) = ("en".into(), "see".into(), "teh".into());
        Some(Correction { lang, before, typed, right: right.into(), refused: Some("the".into()) })
    };
    assert_eq!(taught("see teh bread"), right("teh"), "kept");
    assert_eq!(taught("see bread"), right("bread"), "another word");
    assert_eq!(taught("see the"), None, "the fix was right after all");
    assert_eq!(taught("see xqz"), None, "no word, so nobody knows");
    assert_eq!(taught("quite somewhere else"), None);
    assert_eq!(after_undo(KeyboardMode::Assistive, "see bread"), None, "this mode does not learn");
}
