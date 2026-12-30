use lexidrift_core::align::{Op, align};
use lexidrift_core::analyze::{Analysis, MistakeKind, analyze, correct_keys_per_second, first_try_accuracy};
use lexidrift_core::layout::Layout;
use lexidrift_core::plan::{Line, built_in_lines, least_practised, text_line};
use lexidrift_core::record::{Cue, Input, SCHEMA, Session, SessionHeader, Source, SpeechMark, Trial};
use lexidrift_core::rng::Rng;
use lexidrift_core::stats::summarize;
use lexidrift_core::text::{as_heard, clean, library, split_lines};
use lexidrift_core::trial::{ActiveTrial, KeyInput};

fn layout(lang: &str) -> Layout {
    Layout::built_in().into_iter().find(|l| l.lang == lang).unwrap()
}

fn press(t: u64, code: &str, down: bool, shift: bool) -> KeyInput<'_> {
    KeyInput { t, code, down, shift, caps: false, repeat: false, touch: None }
}

/// Types with a key every 100 ms, each held 40 ms, starting at 500 ms. `<` is Backspace.
fn type_line(target: &str, typing: &str, cue: Cue, layout: &Layout) -> Trial {
    let line = Line { shown: target.into(), spoken: target.into(), target: target.into() };
    let mut trial = ActiveTrial::new(&line, layout, Source::Paragraph, cue, 0, 0, 0);
    let mut t = 500_000;
    for c in typing.chars() {
        let (code, shift) = if c == '<' { ("Backspace", false) } else { layout.key_for(c).unwrap() };
        trial.key(layout, &press(t, code, true, shift));
        trial.key(layout, &press(t + 40_000, code, false, shift));
        t += 100_000;
    }
    trial.finish(t, vec![SpeechMark { t: 200_000, started: true }]).unwrap()
}

fn check(target: &str, typing: &str) -> Analysis {
    let en = layout("en");
    analyze(&type_line(target, typing, Cue::See, &en), &en)
}

fn kinds(a: &Analysis) -> Vec<(MistakeKind, &str, &str, bool)> {
    a.mistakes.iter().map(|m| (m.kind, m.expected.as_str(), m.typed.as_str(), m.corrected)).collect()
}

#[test]
fn teh_is_one_swap_inside_the_word() {
    let a = check("see the dog", "see teh dog");
    assert_eq!(kinds(&a), [(MistakeKind::Swapped, "he", "eh", false)]);
    assert_eq!((a.mistakes[0].word.as_str(), a.mistakes[0].position), ("the", 1));
}

#[test]
fn wrong_key_reports_distance_and_direction() {
    assert_eq!(check("dog", "fog").mistakes[0].offset, Some((1.0, 0.0)));
    // b to d: two and a half keys left and one row up.
    assert_eq!(check("big", "dig").mistakes[0].offset, Some((-2.5, -1.0)));
}

#[test]
fn missed_extra_doubled_and_case() {
    assert_eq!(kinds(&check("bread", "bred")), [(MistakeKind::Missed, "a", "", false)]);
    assert_eq!(kinds(&check("bed", "bexd")), [(MistakeKind::Extra, "", "x", false)]);
    assert_eq!(kinds(&check("bed", "beed")), [(MistakeKind::Doubled, "", "e", false)]);
    assert_eq!(kinds(&check("The", "the")), [(MistakeKind::WrongCase, "T", "t", false)]);
}

#[test]
fn a_forgotten_word_is_one_mistake_not_many_letters() {
    let a = check("the big dog", "the dog");
    assert_eq!(kinds(&a), [(MistakeKind::SkippedWord, "big", "", false)]);
    let a = check("the big dog", "the");
    assert_eq!(kinds(&a).len(), 2);
    // Accuracy still counts every letter left out.
    assert_eq!(a.first_try_accuracy(), 1.0 - 6.0 / 11.0);
}

#[test]
fn the_word_is_kept_as_it_was_typed() {
    let word = |target, typing| check(target, typing).mistakes[0].typed_word.clone();
    assert_eq!(word("see the dog", "see teh dog"), Some("teh".into()));
    assert_eq!(word("see the dog", "see thee dog"), Some("thee".into()));
    assert_eq!(word("see the dog", "see teh<<he dog"), Some("teh".into()));
    // Erased before the word was finished, so nobody knows what it would have been.
    assert_eq!(word("see bread", "see brd<ead"), None);
}

#[test]
fn erased_mistakes_are_kept_and_marked() {
    let a = check("the dog", "teh<<he dog");
    assert_eq!(kinds(&a), [(MistakeKind::Swapped, "he", "eh", true)]);
    assert_eq!(a.final_accuracy(), 1.0);
    assert!(a.first_try_accuracy() < 1.0);
}

#[test]
fn erased_last_key_is_read_the_way_a_person_would() {
    assert_eq!(kinds(&check("dog runs", "dogg< runs")), [(MistakeKind::Doubled, "", "g", true)]);
    assert_eq!(kinds(&check("dog runs", "dof<g runs")), [(MistakeKind::Wrong, "g", "f", true)]);
    assert_eq!(kinds(&check("bread", "bred<ad")), [(MistakeKind::Missed, "a", "", true)]);
}

#[test]
fn erasing_correct_text_is_not_a_mistake() {
    assert_eq!(kinds(&check("the dog", "the d<<<e dog")), []);
}

#[test]
fn unrepaired_gap_is_counted_once() {
    // "bred", erase the d, type d again: the missing "a" is still one mistake.
    assert_eq!(kinds(&check("bread", "bred<d")), [(MistakeKind::Missed, "a", "", false)]);
}

#[test]
fn perfect_line_has_no_mistakes_and_right_timing() {
    let a = check("dog", "dog");
    assert_eq!(kinds(&a), []);
    assert_eq!(a.response_ms, Some(500.0));
    assert_eq!(a.intervals_ms(), [100.0, 100.0]);
    assert_eq!(a.holds_ms, [40.0, 40.0, 40.0]);
    assert_eq!(a.typing_ms, 200.0);
}

#[test]
fn a_skipped_word_counts_all_its_letters_in_a_whole_round() {
    let round = [check("the big dog", "the dog"), check("the", "the")];
    assert_eq!(first_try_accuracy(round.iter()), 1.0 - 3.0 / 14.0);
}

#[test]
fn only_letters_right_first_time_count_as_correct_keys() {
    let rate = |typing| correct_keys_per_second([check("dog", typing)].iter());
    // Two keys in 0.2 seconds, after the one that starts the clock.
    assert_eq!(rate("dog"), Some(10.0));
    assert_eq!(rate("dug"), Some(5.0));
    // Fixing takes time, and does not make the wrong key right.
    assert_eq!(rate("du<og"), Some(2.5));
    // The first key was wrong, so both right ones came after the clock started.
    assert_eq!(rate("fog"), Some(10.0));
    // Words that were never typed add nothing.
    let skipped = check("some friend dairy frame", "some");
    assert_eq!(correct_keys_per_second([skipped].iter()), Some(10.0));
    assert_eq!(correct_keys_per_second([].iter()), None);
}

#[test]
fn fixing_time_is_not_typing_rhythm() {
    // d o x < g: only d-o and o-x are plain typing intervals.
    assert_eq!(check("dog", "dox<g").intervals.len(), 2);
}

#[test]
fn overlapping_keys_keep_their_own_hold_time() {
    let en = layout("en");
    let mut trial = ActiveTrial::new(&text_line("do", Cue::See), &en, Source::Words, Cue::See, 0, 0, 0);
    let events =
        [(0, "KeyD", true), (50_000, "KeyO", true), (80_000, "KeyD", false), (120_000, "KeyO", false)];
    for (t, code, down) in events {
        trial.key(&en, &press(t, code, down, false));
    }
    assert_eq!(analyze(&trial.finish(1, vec![]).unwrap(), &en).holds_ms, [80.0, 70.0]);
}

#[test]
fn hearing_ignores_capitals_and_commas_and_times_from_the_voice() {
    let en = layout("en");
    let a = analyze(&type_line("i see dogs", "I see, dogs.", Cue::Hear, &en), &en);
    assert_eq!(kinds(&a), []);
    assert_eq!(a.response_ms, Some(300.0));
}

#[test]
fn arabic_works_including_the_lam_alef_key() {
    let ar = layout("ar");
    let mut trial = ActiveTrial::new(&text_line("سلام", Cue::See), &ar, Source::Words, Cue::See, 0, 0, 0);
    for (i, code) in ["KeyS", "KeyB", "KeyL"].into_iter().enumerate() {
        trial.key(&ar, &press(i as u64 * 100_000, code, true, false));
    }
    assert_eq!(trial.typed(), "سلام");
    assert_eq!(analyze(&trial.finish(1, vec![]).unwrap(), &ar).mistakes, []);

    // ب instead of ت: three keys to the left on the home row.
    let a = analyze(&type_line("بنت", "بنب", Cue::See, &ar), &ar);
    assert_eq!(a.mistakes[0].offset, Some((-3.0, 0.0)));
}

#[test]
fn caps_lock_changes_letters_only() {
    let en = layout("en");
    assert_eq!(en.output("KeyA", false, true), Some("A"));
    assert_eq!(en.output("KeyA", true, true), Some("a"));
    assert_eq!(en.output("Digit1", false, true), Some("1"));
    assert_eq!(layout("ar").output("KeyF", false, true), Some("ب"));
}

#[test]
fn every_built_in_text_can_be_typed_on_its_layout() {
    for layout in Layout::built_in() {
        let texts = library(&layout.lang).unwrap();
        for text in texts.paragraphs.iter().chain(&texts.words) {
            assert_eq!(clean(text, &layout), *text, "{}", layout.id);
        }
    }
}

#[test]
fn every_round_has_lines() {
    let mut rng = Rng::new(7);
    for layout in Layout::built_in() {
        for source in [Source::Paragraph, Source::Words, Source::Letters] {
            for cue in [Cue::See, Cue::Hear, Cue::Both] {
                let lines = built_in_lines(source, cue, &layout, &mut rng).unwrap();
                assert!(lines.len() >= 3);
                assert!(lines.iter().all(|l| !l.target.is_empty() && !l.spoken.is_empty()));
            }
        }
    }
}

#[test]
fn rounds_stay_balanced() {
    let sources = [Source::Paragraph, Source::Words, Source::Letters];
    let cues = [Cue::See, Cue::Hear, Cue::Both];
    let mut done = Vec::new();
    for _ in 0..18 {
        done.push(least_practised(&done, &sources, &cues));
    }
    for s in sources {
        for c in cues {
            assert_eq!(done.iter().filter(|d| **d == (s, c)).count(), 2);
        }
    }
    assert_ne!(done[0].1, done[1].1);
}

#[test]
fn text_helpers() {
    let en = layout("en");
    assert_eq!(clean("“Don’t”  stop —\nnow…", &en), "\"Don't\" stop - now.");
    assert_eq!(clean("كِتَابٌ", &layout("ar")), "كتاب");
    assert_eq!(as_heard("Well-made, isn't it?"), "well made isn't it");
    let text = "one two three four five six seven eight nine ten eleven";
    let lines = split_lines(text);
    assert!(lines.iter().all(|l| l.chars().count() <= 34));
    assert_eq!(lines.join(" "), text);
}

#[test]
fn alignment_accounts_for_every_character() {
    let mut rng = Rng::new(1);
    for _ in 0..2000 {
        let mut word = || -> Vec<char> {
            let length = *rng.pick(&[0, 1, 3, 5, 7]);
            (0..length).map(|_| *rng.pick(&['a', 'b', 'c'])).collect()
        };
        let (a, b) = (word(), word());
        let (mut t, mut y) = (0, 0);
        for op in align(&a, &b, false) {
            match op {
                Op::Match { .. } | Op::Wrong { .. } => (t, y) = (t + 1, y + 1),
                Op::Swap { .. } => (t, y) = (t + 2, y + 2),
                Op::Missed { .. } => t += 1,
                Op::Extra { .. } => y += 1,
            }
        }
        assert_eq!((t, y), (a.len(), b.len()));
    }
}

#[test]
fn sessions_survive_a_power_cut_but_not_silent_damage() {
    let header = SessionHeader { schema: SCHEMA, started_ms: 5, app: "test".into(), input: Input::Keyboard };
    let trial = type_line("dog", "dig<<og", Cue::See, &layout("en"));
    let line = serde_json::to_string(&trial).unwrap();
    let file = format!("{}\n{line}\n", serde_json::to_string(&header).unwrap());
    let session = Session::parse(&file).unwrap();
    assert_eq!((session.trials, session.cut_off), (vec![trial], false));

    let cut = format!("{file}{}", &line[..40]);
    let session = Session::parse(&cut).unwrap();
    assert_eq!((session.trials.len(), session.cut_off), (1, true));

    assert!(Session::parse(&format!("{cut}\n{line}\n")).is_err());
}

#[test]
fn empty_lines_are_not_saved_and_no_data_is_not_zero() {
    let en = layout("en");
    let trial = ActiveTrial::new(&text_line("dog", Cue::See), &en, Source::Words, Cue::See, 0, 0, 0);
    assert!(trial.finish(1, vec![]).is_none());
    assert_eq!(summarize(&[]), None);
    let s = summarize(&[1.0, 2.0, 3.0, 10.0]).unwrap();
    assert_eq!((s.median, s.mean), (2.5, 4.0));
    assert!((s.variance - 50.0 / 3.0).abs() < 1e-9);
}
