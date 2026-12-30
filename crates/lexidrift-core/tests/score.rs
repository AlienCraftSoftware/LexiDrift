use lexidrift_core::record::{Cue, Source};
use lexidrift_core::score::{Kind, Place, Score, places};

fn kind(cue: Cue) -> Kind {
    Kind { layout: "en".to_owned(), source: Source::Words, cue }
}

fn score(lines: usize, right: f64, speed: f64) -> Score {
    Score { lines, right, speed: Some(speed), mistakes: 0, fixed: 0 }
}

#[test]
fn a_round_is_compared_only_with_earlier_rounds_of_its_kind() {
    let (see, hear) = (kind(Cue::See), kind(Cue::Hear));
    let rounds = [
        (&see, score(5, 90.0, 30.0)),
        (&hear, score(5, 70.0, 20.0)),
        (&see, score(5, 92.0, 28.0)),
        (&see, score(5, 92.0, 31.0)),
        (&hear, score(5, 71.0, 20.0)),
    ];
    let found = places(rounds.iter().map(|(k, s)| (*k, s)));
    let right: Vec<_> = found.iter().map(|p| p.right).collect();
    let speed: Vec<_> = found.iter().map(|p| p.speed).collect();
    assert_eq!(right, [Place::First, Place::First, Place::NewBest, Place::Level, Place::NewBest]);
    assert_eq!(
        speed,
        [Place::First, Place::First, Place::Below { best: 30.0 }, Place::NewBest, Place::Level]
    );
}

#[test]
fn a_round_stopped_early_neither_gets_nor_sets_a_best() {
    let see = kind(Cue::See);
    let rounds = [score(1, 100.0, 90.0), score(5, 80.0, 30.0), score(2, 100.0, 90.0), score(5, 81.0, 30.0)];
    let right: Vec<_> = places(rounds.iter().map(|s| (&see, s))).iter().map(|p| p.right).collect();
    assert_eq!(right, [Place::TooShort, Place::First, Place::TooShort, Place::NewBest]);
}

#[test]
fn a_difference_too_small_to_see_is_not_a_new_best() {
    let see = kind(Cue::See);
    let rounds = [score(5, 91.8, 30.4), score(5, 92.3, 30.1)];
    let last = places(rounds.iter().map(|s| (&see, s)))[1];
    assert_eq!((last.right, last.speed), (Place::Level, Place::Level));
}

#[test]
fn nothing_typed_has_no_speed() {
    assert_eq!(Score::of([].iter()).speed, None);
}
