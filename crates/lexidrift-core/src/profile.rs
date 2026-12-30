//! What to correct for one person, learned from their own mistakes. Saved as `profile.json`, the file a
//! system keyboard reads.
//!
//! A wrong correction is worse than none: it changes a word the person got right. So a habit is only
//! used when it came back often enough, and a real word is never changed, even when it was a mistake.

use crate::analyze::MistakeKind;
use crate::correct::{Corrector, Dictionary, is_word};
use crate::keyboard::NoticedWord;
use crate::layout::Layout;
use crate::map::{Entry, Pattern, attempts, patterns, plain_word, words};
use crate::record::Source;
use crate::stats::likely_rate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: u32 = 1;
/// A word is corrected when this mistake probably means that word at least this often. Seen four times
/// out of four is just enough; three times is not.
const SURE: f64 = 0.5;
/// Parts the rounds are cut into for the test.
const PARTS: usize = 10;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    /// Changes when the shape of the file changes.
    pub schema: u32,
    pub about: String,
    pub keyboards: Vec<KeyboardProfile>,
}

/// What is known about one person on one keyboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyboardProfile {
    pub layout: String,
    pub lang: String,
    pub lines: usize,
    /// Whole words to correct: `teh` to `the`.
    pub words: Vec<WordFix>,
    /// Letter habits that keep coming back. They also correct words never practised, when exactly one
    /// real word fits.
    pub letters: Vec<LetterHabit>,
    /// Mistakes that are not corrected, and why.
    pub waiting: Vec<Waiting>,
    /// `None` until there is more than one round.
    pub test: Option<TestResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordFix {
    pub typed: String,
    pub word: String,
    pub count: usize,
    /// The low end of how often this mistake probably means this word, 0 to 1.
    pub confidence: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LetterHabit {
    pub kind: MistakeKind,
    pub expected: String,
    pub typed: String,
    pub count: usize,
    /// The low end of how often it happens on these letters, 0 to 1.
    pub rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Waiting {
    pub typed: String,
    pub word: String,
    pub count: usize,
    pub why: Why,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// `strait` for `straight`: both are words, so only the sentence could tell.
    RealWord,
    SeenTooLittle,
    /// The same mistake has stood for different words.
    SeveralWords,
    /// Without a word list there is no way to know which words to leave alone.
    NoDictionary,
}

/// Each part of the typing corrected with only what was learned before it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestResult {
    /// Mistyped words, also those the person fixed themselves.
    pub mistakes: usize,
    pub fixed: usize,
    /// Mistyped words changed into another wrong word.
    pub fixed_wrongly: usize,
    pub right_words: usize,
    /// Right words that would have been changed. The number to keep at zero.
    pub spoiled: usize,
}

impl Profile {
    pub fn new(keyboards: Vec<KeyboardProfile>) -> Self {
        let about = "Personal corrections made by LexiDrift from the sessions folder. Not a medical result.";
        Self { schema: SCHEMA, about: about.to_owned(), keyboards }
    }

    pub fn parse(json: &str) -> Result<Self, String> {
        let profile: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if profile.schema != SCHEMA {
            return Err(format!("schema {} is not supported", profile.schema));
        }
        Ok(profile)
    }
}

/// Learns from all lines on one keyboard, and from words noticed in its language. Entries from other
/// keyboards are left out.
pub fn learn(
    entries: &[Entry],
    noticed: &[NoticedWord],
    layout: &Layout,
    dictionary: Option<&dyn Dictionary>,
) -> KeyboardProfile {
    let entries: Vec<Entry> = entries.iter().filter(|e| e.trial.layout == layout.id).copied().collect();
    let test = dictionary.and_then(|d| test(&entries, layout, d));
    KeyboardProfile { test, ..learn_untested(&entries, noticed, layout, dictionary) }
}

/// How often a word was typed this wrong way, and in how many rounds or on how many days.
#[derive(Default)]
struct Seen {
    count: usize,
    times: usize,
}

fn learn_untested(
    entries: &[Entry],
    noticed: &[NoticedWord],
    layout: &Layout,
    dictionary: Option<&dyn Dictionary>,
) -> KeyboardProfile {
    let mut found: BTreeMap<(String, String), Seen> = BTreeMap::new();
    let rounds = words(entries).into_iter().map(|w| (w.typed, w.word, w.count, w.rounds));
    let days = noticed.iter().filter(|w| w.lang == layout.lang);
    let days = days.map(|w| (w.typed.clone(), w.word.clone(), w.count, w.days));
    for (typed, word, count, times) in rounds.chain(days) {
        let seen = found.entry((typed, word)).or_default();
        seen.count += count;
        seen.times += times;
    }
    let mut meanings: BTreeMap<String, usize> = BTreeMap::new();
    for ((typed, _), seen) in &found {
        *meanings.entry(typed.clone()).or_default() += seen.count;
    }
    let mut found: Vec<_> = found.into_iter().collect();
    found.sort_by_key(|(_, seen)| std::cmp::Reverse(seen.count));
    let (mut fixes, mut waiting) = (Vec::new(), Vec::new());
    for ((typed, word), seen) in found {
        let count = seen.count;
        match judge(&typed, &seen, meanings[&typed], dictionary) {
            Ok(confidence) => fixes.push(WordFix { typed, word, count, confidence }),
            Err(why) => waiting.push(Waiting { typed, word, count, why }),
        }
    }
    let habits = patterns(entries, layout).into_iter().filter(|p| dictionary.is_some() && is_habit(p));
    KeyboardProfile {
        layout: layout.id.clone(),
        lang: layout.lang.clone(),
        lines: entries.len(),
        words: fixes,
        letters: habits
            .map(|p| LetterHabit {
                kind: p.kind,
                expected: p.expected,
                typed: p.typed,
                count: p.count,
                rate: p.rate_low,
            })
            .collect(),
        waiting,
        test: None,
    }
}

/// How sure it is that this mistake means this word, or why it must wait.
fn judge(typed: &str, seen: &Seen, all: usize, dictionary: Option<&dyn Dictionary>) -> Result<f64, Why> {
    if is_word(dictionary.ok_or(Why::NoDictionary)?, typed) {
        return Err(Why::RealWord);
    }
    let (sure, _) = likely_rate(seen.count, all);
    match sure >= SURE && seen.times > 1 {
        true => Ok(sure),
        false if all > seen.count => Err(Why::SeveralWords),
        false => Err(Why::SeenTooLittle),
    }
}

fn is_habit(p: &Pattern) -> bool {
    let letters = |s: &str| s.chars().all(char::is_alphabetic);
    p.repeating
        && !matches!(p.kind, MistakeKind::WrongCase | MistakeKind::SkippedWord)
        && letters(&p.expected)
        && letters(&p.typed)
}

fn test(entries: &[Entry], layout: &Layout, dictionary: &dyn Dictionary) -> Option<TestResult> {
    let mut by_round: BTreeMap<(u64, u32), Vec<Entry>> = BTreeMap::new();
    for entry in entries {
        by_round.entry((entry.session, entry.round)).or_default().push(*entry);
    }
    let rounds: Vec<Vec<Entry>> = by_round.into_values().collect();
    if rounds.len() < 2 {
        return None;
    }
    let mut result = TestResult::default();
    for (i, part) in rounds.chunks(rounds.len().div_ceil(PARTS)).enumerate().skip(1) {
        let before = rounds[..i * rounds.len().div_ceil(PARTS)].concat();
        let learned = learn_untested(&before, &[], layout, Some(dictionary));
        let corrector = Corrector::new(&learned, dictionary);
        for entry in part.iter().flatten().filter(|e| e.trial.source != Source::Letters) {
            for (word, typed, _) in attempts(entry) {
                result.mistakes += 1;
                match corrector.word(&typed) {
                    Some(fix) if fix == word => result.fixed += 1,
                    Some(_) => result.fixed_wrongly += 1,
                    None => {}
                }
            }
            for word in entry.trial.target.split(' ').filter(|w| !plain_word(w).is_empty()) {
                result.right_words += 1;
                result.spoiled += usize::from(corrector.word(word).is_some());
            }
        }
    }
    Some(result)
}
