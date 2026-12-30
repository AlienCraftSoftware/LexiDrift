use lexidrift_core::analyze::{Analysis, MistakeKind, analyze};
use lexidrift_core::layout::Layout;
use lexidrift_core::map::{Clue, Entry, MistakeMap, Verdict, build, graph, shared_key_mistakes};
use lexidrift_core::record::Trial;
use lexidrift_core::stats::likely_rate;

mod typist;
use typist::{Habits, session};

fn layout(lang: &str) -> Layout {
    Layout::built_in().into_iter().find(|l| l.lang == lang).unwrap()
}

fn map_of(lang: &str, habits: &Habits, rounds: u32, seed: u64) -> MistakeMap {
    let layout = layout(lang);
    let typed: Vec<(Trial, Analysis)> = session(&layout, habits, rounds, seed)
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
    build(&entries, &layout)
}

fn verdict(map: &MistakeMap, about: &str, first: &str) -> Verdict {
    map.comparisons.iter().find(|c| c.about == about && c.first.name == first).unwrap().verdict
}

#[test]
fn finds_the_habits_it_was_given() {
    let map = map_of("en", &Habits::example(), 90, 1);
    let teh = map.words.iter().find(|w| w.word == "the").unwrap();
    assert_eq!((teh.typed.as_str(), teh.repeating), ("teh", true));
    assert!(teh.rate_low < 0.6 && 0.6 < teh.rate_high, "{teh:?}");

    let b = map.patterns.iter().find(|p| p.kind == MistakeKind::Wrong && p.expected == "b").unwrap();
    assert_eq!((b.typed.as_str(), b.repeating), ("d", true));
    assert!(b.clues.contains(&Clue::LooksAlike));

    assert_eq!(verdict(&map, "Wrong letters", "hearing"), Verdict::FirstIsHarder);
    assert_eq!(map.slow_letters.first().map(|s| s.letter.as_str()), Some("q"));
}

#[test]
fn tells_where_in_the_word_it_goes_wrong() {
    let habits = Habits { noise: 0.01, teh: 0.0, b_as_d_when_hearing: 0.0, drops_last: 0.2 };
    let map = map_of("en", &habits, 45, 4);
    assert_eq!(verdict(&map, "Place in the word", "last letter"), Verdict::FirstIsHarder);
    assert_eq!(verdict(&map, "Place in the word", "first letter"), Verdict::NoClearDifference);
}

#[test]
fn rare_slips_are_not_called_habits() {
    let noise = Habits { noise: 0.02, teh: 0.0, b_as_d_when_hearing: 0.0, drops_last: 0.0 };
    let map = map_of("en", &noise, 300, 6);
    let habits = map.patterns.iter().filter(|p| p.repeating).count();
    assert!(map.patterns.iter().any(|p| p.count >= 3), "the test needs slips that repeat by chance");
    assert!(habits <= 1, "{habits} habits found in plain noise");
}

#[test]
fn does_not_invent_causes_for_plain_noise() {
    let noise = Habits { noise: 0.04, teh: 0.0, b_as_d_when_hearing: 0.0, drops_last: 0.0 };
    let (mut claims, mut asked, mut silent) = (0, 0, 0);
    for seed in 0..100 {
        for c in map_of("en", &noise, 45, seed).comparisons {
            asked += 1;
            silent += usize::from(c.verdict == Verdict::NotEnoughYet);
            claims += usize::from(matches!(c.verdict, Verdict::FirstIsHarder | Verdict::SecondIsHarder));
        }
    }
    println!("{claims} false claims in {asked} comparisons");
    assert!(asked == 700 && silent == 0, "{silent} comparisons had nothing to say");
    assert!(claims * 100 <= asked, "{claims} false claims in {asked}");
}

#[test]
fn little_typing_gives_no_verdicts() {
    let map = map_of("en", &Habits::example(), 2, 3);
    assert!(map.comparisons.iter().all(|c| c.verdict == Verdict::NotEnoughYet), "{:?}", map.comparisons);
    let empty = map_of("en", &Habits::example(), 0, 3);
    assert_eq!((empty.lines, empty.accuracy, empty.patterns.len()), (0, None, 0));
}

#[test]
fn arabic_has_a_map_too() {
    let noise = Habits { noise: 0.1, teh: 0.0, b_as_d_when_hearing: 0.0, drops_last: 0.0 };
    let map = map_of("ar", &noise, 45, 5);
    assert!(map.lines > 100 && !map.words.is_empty());
    assert!(map.patterns.iter().all(|p| p.tries > 0), "every mistake must have had a chance to happen");
}

#[test]
fn the_same_slip_on_two_keyboards_points_to_the_place() {
    let mut maps = [map_of("en", &Habits::example(), 0, 0), map_of("ar", &Habits::example(), 0, 0)];
    for map in &mut maps {
        map.keys.push(lexidrift_core::map::KeyStat {
            code: "KeyD".into(),
            tries: 50,
            mistakes: 4,
            pressed_instead: vec![("KeyF".into(), 4)],
        });
    }
    assert_eq!(shared_key_mistakes(&maps), [("KeyD".into(), "KeyF".into())]);
    assert_eq!(shared_key_mistakes(&maps[..1]), []);
}

#[test]
fn every_graph_edge_joins_two_nodes() {
    let map = map_of("en", &Habits::example(), 45, 2);
    let graph = graph(&map, &layout("en"));
    let has = |id: &str| graph.nodes.iter().any(|n| n.id == id);
    assert!(graph.edges.iter().all(|e| has(&e.from) && has(&e.to)));
    assert!(graph.edges.iter().any(|e| e.from.ends_with("word/the") && e.to.ends_with("word/teh")));
}

#[test]
fn few_tries_give_a_wide_range() {
    let (low, high) = likely_rate(2, 4);
    assert!(low < 0.2 && high > 0.8);
    let (low, high) = likely_rate(50, 100);
    assert!(low > 0.4 && high < 0.6);
    assert_eq!(likely_rate(0, 0), (0.0, 1.0));
}
