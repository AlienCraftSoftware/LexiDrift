//! Plain sentences about mistakes and what they depend on.

use crate::{Text, Translator, id};
use lexidrift_core::analyze::{Mistake, MistakeKind};
use lexidrift_core::map::{Clue, Comparison, Pattern, Verdict};

impl Translator {
    /// Such as `In "the": typed "eh" for "he" (swapped)`.
    pub fn mistake(self, m: &Mistake) -> String {
        let (typed, expected) = (self.quoted(&m.typed), self.quoted(&m.expected));
        let place = m.offset.map(|offset| self.place(offset)).unwrap_or_default();
        let sentence = match m.kind {
            MistakeKind::Swapped => id::MISTAKE_SWAPPED,
            MistakeKind::Wrong if m.offset.is_some() => id::MISTAKE_WRONG_AT,
            MistakeKind::Wrong => id::MISTAKE_WRONG,
            MistakeKind::WrongCase => id::MISTAKE_CAPITAL,
            MistakeKind::Missed => id::MISTAKE_MISSED,
            MistakeKind::Extra => id::MISTAKE_EXTRA,
            MistakeKind::Doubled => id::MISTAKE_DOUBLED,
            MistakeKind::SkippedWord => id::MISTAKE_SKIPPED_WORD,
        };
        self.fill(
            sentence,
            &[("word", &m.word), ("typed", &typed), ("expected", &expected), ("place", &place)],
        )
    }

    /// Such as `Typed "d" for "b"`.
    pub fn pattern(self, p: &Pattern) -> String {
        self.letters(p.kind, &p.typed, &p.expected)
    }

    /// A kind of mistake on these letters.
    pub fn letters(self, kind: MistakeKind, typed: &str, expected: &str) -> String {
        let sentence = match kind {
            MistakeKind::Swapped | MistakeKind::Wrong => id::PATTERN_TYPED,
            MistakeKind::WrongCase => id::PATTERN_CAPITAL,
            MistakeKind::Missed => id::PATTERN_MISSED,
            MistakeKind::Extra => id::PATTERN_EXTRA,
            MistakeKind::Doubled => id::PATTERN_DOUBLED,
            MistakeKind::SkippedWord => id::PATTERN_SKIPPED,
        };
        self.fill(sentence, &[("typed", &self.quoted(typed)), ("expected", &self.quoted(expected))])
    }

    /// The clues in one list, or nothing when there are none.
    pub fn clues(self, clues: &[Clue]) -> Option<String> {
        let name = |clue: &Clue| match clue {
            Clue::NextKey => id::CLUE_NEXT_KEY,
            Clue::MirrorFinger => id::CLUE_MIRROR_FINGER,
            Clue::LooksAlike => id::CLUE_LOOKS_ALIKE,
            Clue::SoundsAlike => id::CLUE_SOUNDS_ALIKE,
        };
        clues.iter().map(|c| self.text(name(c)).to_owned()).reduce(|list, next| self.both(&list, &next))
    }

    /// Never claims more than the lines support.
    pub fn comparison(self, c: &Comparison) -> String {
        let sentence = match c.verdict {
            Verdict::NotEnoughYet => id::DEPENDS_NOT_ENOUGH,
            Verdict::NoClearDifference => id::DEPENDS_NO_DIFFERENCE,
            Verdict::FirstIsHarder => id::DEPENDS_MORE,
            Verdict::SecondIsHarder => id::DEPENDS_FEWER,
        };
        self.fill(
            sentence,
            &[
                ("about", &self.term(c.about)),
                ("first", &self.term(c.first.name)),
                ("second", &self.term(c.second.name)),
                ("first_rate", &self.number(c.first.rate, 1)),
                ("second_rate", &self.number(c.second.rate, 1)),
            ],
        )
    }

    /// The core names what it compares in English, as saved in `map.json`.
    fn term(self, name: &'static str) -> &'static str {
        term_id(name).map_or(name, |text| self.text(text))
    }

    fn quoted(self, letters: &str) -> String {
        if letters == " " { self.text(id::MISTAKE_SPACE).to_owned() } else { format!("\"{letters}\"") }
    }

    fn both(self, first: &str, second: &str) -> String {
        self.fill(id::COMMON_BOTH, &[("first", &first), ("second", &second)])
    }

    /// How far the pressed key is from the right one: `2.5 keys left, 1 key up`.
    fn place(self, (right, down): (f32, f32)) -> String {
        let part = |distance: f32, forward: Text, back: Text| {
            let keys = self.count(id::PLACE_KEYS, f64::from(distance.abs()));
            let side = if distance > 0.0 { forward } else { back };
            (distance != 0.0).then(|| self.fill(side, &[("keys", &keys)]))
        };
        let across = part(right, id::PLACE_RIGHT, id::PLACE_LEFT);
        let along = part(down, id::PLACE_DOWN, id::PLACE_UP);
        match (across, along) {
            (Some(across), Some(along)) => self.both(&across, &along),
            (Some(one), None) | (None, Some(one)) => one,
            (None, None) => self.text(id::PLACE_SAME_KEY).to_owned(),
        }
    }
}

/// The text for a name the core uses in a [`Comparison`].
pub fn term_id(name: &str) -> Option<Text> {
    Some(match name {
        "All mistakes" => id::ABOUT_ALL_MISTAKES,
        "Wrong letters" => id::ABOUT_WRONG_LETTERS,
        "Missed letters" => id::ABOUT_MISSED_LETTERS,
        "Place in the word" => id::ABOUT_PLACE_IN_WORD,
        "Side of the keyboard" => id::ABOUT_SIDE,
        "hearing" => id::SIDE_HEARING,
        "seeing" => id::SIDE_SEEING,
        "random letters" => id::SIDE_RANDOM_LETTERS,
        "real words" => id::SIDE_REAL_WORDS,
        "first letter" => id::SIDE_FIRST_LETTER,
        "middle letters" => id::SIDE_MIDDLE_LETTERS,
        "last letter" => id::SIDE_LAST_LETTER,
        "left hand" => id::SIDE_LEFT_HAND,
        "right hand" => id::SIDE_RIGHT_HAND,
        _ => return None,
    })
}
