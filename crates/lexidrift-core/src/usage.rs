//! What a system keyboard counts while someone types in other programs: how much, how fast, and who fixed
//! the mistakes. Only numbers for each day, never the text.

use crate::score::WORD;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::ops::AddAssign;

/// A longer pause is thinking, not typing.
const PAUSE_MS: u64 = 2000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counts {
    /// Words that ended with a space.
    pub words: u64,
    /// The letters of those words, and the space after each.
    pub characters: u64,
    pub typing_ms: u64,
    /// Words that are in no word list. Also those that were fixed.
    pub misspelled: u64,
    /// The person went back and fixed it.
    pub fixed_by_you: u64,
    pub fixed_by_keyboard: u64,
    /// Suggestions the person took.
    pub suggestions_taken: u64,
    /// Changes by the keyboard that the person took back.
    pub taken_back: u64,
}

impl Counts {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// `None` when nothing was timed.
    pub fn characters_a_minute(&self) -> Option<f64> {
        (self.typing_ms > 0).then(|| self.characters as f64 * 60_000.0 / self.typing_ms as f64)
    }

    /// Measured as in the practice rounds.
    pub fn words_a_minute(&self) -> Option<f64> {
        self.characters_a_minute().map(|c| c / WORD)
    }
}

impl AddAssign for Counts {
    fn add_assign(&mut self, more: Self) {
        self.words += more.words;
        self.characters += more.characters;
        self.typing_ms += more.typing_ms;
        self.misspelled += more.misspelled;
        self.fixed_by_you += more.fixed_by_you;
        self.fixed_by_keyboard += more.fixed_by_keyboard;
        self.suggestions_taken += more.suggestions_taken;
        self.taken_back += more.taken_back;
    }
}

/// Saved as `usage.json`: a date such as `2026-12-29`, then a language, then the numbers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Usage {
    pub days: BTreeMap<String, BTreeMap<String, Counts>>,
}

impl Usage {
    pub fn add(&mut self, day: &str, lang: &str, counts: Counts) {
        if !counts.is_empty() {
            *self.days.entry(day.to_owned()).or_default().entry(lang.to_owned()).or_default() += counts;
        }
    }

    pub fn merge(&mut self, more: &Self) {
        for (day, langs) in &more.days {
            langs.iter().for_each(|(lang, counts)| self.add(day, lang, *counts));
        }
    }

    /// All languages on one day.
    pub fn on(&self, day: &str) -> Counts {
        sum(self.days.get(day).into_iter().flat_map(BTreeMap::values))
    }

    pub fn total(&self) -> Counts {
        sum(self.days.values().flat_map(BTreeMap::values))
    }
}

fn sum<'a>(all: impl Iterator<Item = &'a Counts>) -> Counts {
    all.fold(Counts::default(), |mut sum, counts| {
        sum += *counts;
        sum
    })
}

/// Times the word being typed. It is told that a key was pressed, never which one.
#[derive(Debug, Default)]
pub struct Pace {
    last: Option<u64>,
    typing_ms: u64,
    keys: usize,
}

impl Pace {
    /// `types` is false for the key that ends the word. The time may start anywhere.
    pub fn key(&mut self, now_ms: u64, types: bool) {
        let gap = self.last.map_or(0, |last| now_ms.saturating_sub(last));
        self.typing_ms += if gap <= PAUSE_MS { gap } else { 0 };
        self.last = Some(now_ms);
        self.keys += usize::from(types);
    }

    /// The person went somewhere else: this word will not be finished here.
    pub fn left(&mut self) {
        *self = Self::default();
    }

    /// The time for a finished word. `None` when most of it was not typed: pasted, or asked for twice.
    pub fn word(&mut self, characters: usize) -> Option<u64> {
        let done = std::mem::take(self);
        self.last = done.last;
        (characters > 0 && done.keys * 2 >= characters).then_some(done.typing_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn types(pace: &mut Pace, from: u64, keys: u64) -> u64 {
        (0..keys).for_each(|i| pace.key(from + i * 200, true));
        let end = from + keys * 200;
        pace.key(end, false);
        end
    }

    #[test]
    fn time_counts_typing_and_not_thinking() {
        let mut pace = Pace::default();
        let end = types(&mut pace, 1_000, 4);
        assert_eq!(pace.word(4), Some(800));
        assert_eq!(pace.word(4), None, "asked for twice");
        types(&mut pace, end + 60_000, 4);
        assert_eq!(pace.word(4), Some(800), "the minute before it was a pause");
        types(&mut pace, 200_000, 1);
        assert_eq!(pace.word(20), None, "pasted");
        types(&mut pace, 300_000, 3);
        pace.left();
        assert_eq!(pace.word(3), None);
    }

    #[test]
    fn days_and_languages_add_up() {
        let counts =
            Counts { words: 10, characters: 50, typing_ms: 30_000, misspelled: 1, ..Counts::default() };
        assert_eq!((counts.words_a_minute(), counts.characters_a_minute()), (Some(20.0), Some(100.0)));
        assert_eq!(Counts::default().words_a_minute(), None);
        let mut usage = Usage::default();
        usage.add("2026-12-29", "en", counts);
        usage.add("2026-12-29", "ar", counts);
        usage.add("2026-12-30", "en", Counts::default());
        assert_eq!(usage.days.len(), 1, "nothing typed, nothing saved");
        let mut both = usage.clone();
        both.merge(&usage);
        both.add("2026-12-30", "en", counts);
        assert_eq!((both.on("2026-12-29").words, both.total().words), (40, 50));
        let json = serde_json::to_string(&both).unwrap();
        assert_eq!(serde_json::from_str::<Usage>(&json).unwrap(), both);
    }
}
