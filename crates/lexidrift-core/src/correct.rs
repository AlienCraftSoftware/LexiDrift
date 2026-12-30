//! Corrects text with a person's own [`KeyboardProfile`].

use crate::analyze::MistakeKind;
use crate::profile::{KeyboardProfile, LetterHabit};
use crate::text::is_punctuation;
use std::collections::{BTreeMap, BTreeSet};

/// Shorter words have too many neighbours to guess from one letter.
const SHORTEST: usize = 3;

/// A list of real words. Each interface brings its own: Windows, a phone and a browser all have one.
pub trait Dictionary {
    fn knows(&self, word: &str) -> bool;

    /// The most likely word that was meant, if there is one.
    fn suggest(&self, _word: &str) -> Option<String> {
        None
    }
}

/// Also finds words that are always written with a capital, such as `english`.
pub(crate) fn is_word(dictionary: &dyn Dictionary, word: &str) -> bool {
    dictionary.knows(word) || dictionary.knows(&capitalized(word))
}

pub struct Corrector<'a> {
    words: BTreeMap<&'a str, &'a str>,
    letters: &'a [LetterHabit],
    dictionary: &'a dyn Dictionary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corrected {
    pub text: String,
    /// What was typed and what it became, in order.
    pub changes: Vec<(String, String)>,
}

impl<'a> Corrector<'a> {
    pub fn new(profile: &'a KeyboardProfile, dictionary: &'a dyn Dictionary) -> Self {
        let words = profile.words.iter().map(|w| (w.typed.as_str(), w.word.as_str())).collect();
        Self { words, letters: &profile.letters, dictionary }
    }

    /// Corrects every word, and leaves everything else as it is.
    pub fn text(&self, text: &str) -> Corrected {
        let mut changes = Vec::new();
        let corrected = text
            .split_inclusive(char::is_whitespace)
            .map(|piece| {
                let typed = piece.trim_end_matches(char::is_whitespace);
                let Some(word) = self.word(typed) else { return piece.to_owned() };
                changes.push((typed.to_owned(), word.clone()));
                word + &piece[typed.len()..]
            })
            .collect();
        Corrected { text: corrected, changes }
    }

    /// The corrected word with its capitals and punctuation, or `None` to leave it alone.
    pub fn word(&self, typed: &str) -> Option<String> {
        self.fix(typed).map(|(word, _)| word)
    }

    /// The same, with where the fix comes from.
    fn fix(&self, typed: &str) -> Option<(String, Reason)> {
        let core = typed.trim_matches(is_punctuation);
        // Leaves addresses, file names and codes alone.
        if core.is_empty() || !core.chars().all(|c| c.is_alphabetic() || c == '\'') {
            return None;
        }
        let plain = core.to_lowercase();
        // A real word stays, whatever the profile says: the word list may know more than when it was made.
        if is_word(self.dictionary, core) || is_word(self.dictionary, &plain) {
            return None;
        }
        let (word, reason) = match self.words.get(plain.as_str()) {
            Some(word) => ((*word).to_owned(), Reason::OwnMistake),
            // An unknown word with a capital is most likely a name.
            None if core == plain => (self.only_word_that_fits(&plain)?, Reason::LetterHabit),
            None => return None,
        };
        let start = typed.find(core)?;
        Some((format!("{}{}{}", &typed[..start], like(core, &word), &typed[start + core.len()..]), reason))
    }

    /// Undoes one letter habit in one place. Two possible words mean a guess, so then nothing.
    fn only_word_that_fits(&self, typed: &str) -> Option<String> {
        let letters: Vec<char> = typed.chars().collect();
        if letters.len() < SHORTEST {
            return None;
        }
        let tries: BTreeSet<String> = self.letters.iter().flat_map(|habit| undo(habit, &letters)).collect();
        let mut words = tries.into_iter().filter(|word| is_word(self.dictionary, word));
        let word = words.next()?;
        words.next().is_none().then_some(word)
    }
}

/// The likely spelling of any misspelled word, not only this person's own mistakes. It is a guess, so it
/// must only be offered and never made by itself.
pub fn spelling(dictionary: &dyn Dictionary, typed: &str) -> Option<String> {
    let core = typed.trim_matches(is_punctuation);
    // A capital most likely means a name, which no list knows.
    let checked = core.chars().all(|c| c.is_alphabetic() && !c.is_uppercase() || c == '\'');
    if !checked || core.chars().count() < SHORTEST || is_word(dictionary, core) {
        return None;
    }
    let word = dictionary.suggest(core).filter(|word| word != core)?;
    let start = typed.find(core)?;
    Some(format!("{}{word}{}", &typed[..start], &typed[start + core.len()..]))
}

/// Why a word is fixed, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The person makes this very mistake.
    OwnMistake,
    /// A letter habit explains it.
    LetterHabit,
    /// The closest common word.
    CommonTypo,
    /// The model chose it from the sentence.
    Model,
    /// Only a guess from the word list.
    WordList,
    /// It is a word, so it stays.
    RealWord,
    /// It is no word, and nothing fits.
    NothingFits,
}

/// The word that could be meant and why, whatever the settings say. For showing, not for typing: it asks
/// the word list more than a driver needs.
pub fn reason(
    keyboard: Option<&KeyboardProfile>,
    dictionary: &dyn Dictionary,
    typed: &str,
) -> (Option<String>, Reason) {
    if let Some((word, reason)) = keyboard.and_then(|k| Corrector::new(k, dictionary).fix(typed)) {
        return (Some(word), reason);
    }
    let core = typed.trim_matches(is_punctuation);
    if is_word(dictionary, core) || is_word(dictionary, &core.to_lowercase()) {
        return (None, Reason::RealWord);
    }
    let word = spelling(dictionary, typed);
    let reason = if word.is_some() { Reason::WordList } else { Reason::NothingFits };
    (word, reason)
}

/// Every text that this habit could have turned into `typed`.
fn undo(habit: &LetterHabit, typed: &[char]) -> Vec<String> {
    let wrong: Vec<char> = habit.typed.chars().collect();
    let right: Vec<char> = habit.expected.chars().collect();
    (0..=typed.len())
        .filter(|&i| typed[i..].starts_with(&wrong))
        // Only the second of two equal letters is a double press.
        .filter(|&i| habit.kind != MistakeKind::Doubled || i > 0 && typed[i - 1] == typed[i])
        .map(|i| typed[..i].iter().chain(&right).chain(&typed[i + wrong.len()..]).collect())
        .collect()
}

/// Gives `word` the capitals of `typed`.
pub(crate) fn like(typed: &str, word: &str) -> String {
    let mut letters = typed.chars().filter(|c| c.is_alphabetic());
    let first = letters.next().is_some_and(char::is_uppercase);
    let mut rest = letters.peekable();
    if first && rest.peek().is_some() && rest.all(char::is_uppercase) {
        word.to_uppercase()
    } else if first {
        capitalized(word)
    } else {
        word.to_owned()
    }
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}
