//! Fixing words while someone types. Every keyboard driver uses this, so all of them behave the same:
//! Space fixes the word before the cursor, and Backspace right after it brings back what was typed.
//!
//! It keeps no record of typing. In memory are the last fix, the word being erased, and the words whose fix
//! was refused, until the program closes.

use crate::align::{Op, align};
use crate::correct::{Corrector, Dictionary, is_word, spelling};
use crate::keyboard::KeyboardMode;
use crate::map::plain_word;
use crate::profile::KeyboardProfile;
use crate::text::is_punctuation;
use std::collections::BTreeSet;

/// How many characters before the cursor a driver has to supply. Longer words are left alone.
pub const LOOK_BACK: usize = 64;
/// A word with more differences than this is another word, not a fixed one.
const MOST_DIFFERENCES: usize = 2;
const SHORTEST: usize = 3;

/// Replace `remove`, which ends at the cursor, with `insert`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub remove: String,
    pub insert: String,
}

/// What a driver should do when Space is pressed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// Type it, as always.
    Type,
    /// Make this change instead, then call [`Live::fixed`].
    Fix(Change),
    /// Type it, and show this change. Once it can be seen, call [`Live::offer`].
    Offer(Change),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub act: Act,
    /// A mistake and the word it became, to be learned.
    pub noticed: Option<(String, String)>,
    /// What to count, in the modes that learn.
    pub word: Option<Word>,
}

/// The word that Space ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    /// Its letters and signs, without the space.
    pub characters: usize,
    pub misspelled: bool,
    /// It replaces a mistake that was fixed before it was ended, so that one was not counted yet.
    pub fixed_early: bool,
}

#[derive(Debug, Default)]
pub struct Live {
    last: Option<Change>,
    offer: Option<Change>,
    erased: Option<Erased>,
    refused: BTreeSet<String>,
}

/// The word that was before the cursor when the person began to erase.
#[derive(Debug)]
struct Erased {
    lead: String,
    word: String,
    /// There was a space after it.
    finished: bool,
}

/// The text before the last word, and that word.
pub fn last_word(before: &str) -> (&str, &str) {
    let start = before.rfind(char::is_whitespace);
    let start = start.map_or(0, |i| i + before[i..].chars().next().map_or(0, char::len_utf8));
    before.split_at(start)
}

impl Live {
    /// Decides what Space does with the word before the cursor. The settings are the mode, and whether to
    /// suggest.
    pub fn on_space(
        &mut self,
        (mode, suggest): (KeyboardMode, bool),
        keyboard: Option<&KeyboardProfile>,
        dictionary: &dyn Dictionary,
        before: &str,
        after: Option<char>,
    ) -> Space {
        let early = self.erased.as_ref().is_some_and(|erased| !erased.finished);
        let noticed = if mode.learns() { self.noticed(dictionary, before) } else { None };
        let word = mode.learns().then(|| {
            let typed = last_word(before).1;
            let core = typed.trim_matches(is_punctuation);
            let letters = !core.is_empty() && core.chars().all(|c| c.is_alphabetic() || c == '\'');
            Word {
                characters: typed.chars().count(),
                misspelled: letters
                    && !is_word(dictionary, core)
                    && !is_word(dictionary, &core.to_lowercase()),
                fixed_early: early && noticed.is_some(),
            }
        });
        if mode == KeyboardMode::Off || !suggest && !mode.fixes() {
            return Space { act: Act::Type, noticed, word };
        }
        let own = keyboard.and_then(|k| self.space(&Corrector::new(k, dictionary), before, after));
        let act = match own {
            Some(change) if mode.fixes() => Act::Fix(change),
            own if suggest => {
                own.or_else(|| self.spelling(dictionary, before, after)).map_or(Act::Type, Act::Offer)
            }
            _ => Act::Type,
        };
        Space { act, noticed, word }
    }

    /// What Backspace should do instead of erasing. Then call [`Self::undone`].
    pub fn on_backspace(&mut self, mode: KeyboardMode, before: &str) -> Option<Change> {
        if mode == KeyboardMode::Off {
            return None;
        }
        let undo = self.backspace(before);
        if undo.is_none() && mode.learns() {
            self.erasing(before);
        }
        undo
    }

    /// What Space should do instead of typing a space. `None`: just type it.
    ///
    /// `before` is the text before the cursor, and `after` the character behind it.
    pub fn space(&self, corrector: &Corrector, before: &str, after: Option<char>) -> Option<Change> {
        self.replace(before, after, |word| corrector.word(word))
    }

    /// A likely spelling for the word before the cursor, only to be offered.
    pub fn spelling(&self, dictionary: &dyn Dictionary, before: &str, after: Option<char>) -> Option<Change> {
        self.replace(before, after, |word| spelling(dictionary, word))
    }

    fn replace(
        &self,
        before: &str,
        after: Option<char>,
        fix: impl Fn(&str) -> Option<String>,
    ) -> Option<Change> {
        // Inside a word, only half of it is before the cursor.
        if after.is_some_and(char::is_alphanumeric) {
            return None;
        }
        let (_, word) = last_word(before);
        if word.chars().count() >= LOOK_BACK || self.refused.contains(word) {
            return None;
        }
        Some(Change { remove: word.to_owned(), insert: fix(word)? + " " })
    }

    /// What Backspace should do instead of erasing. `None`: just erase.
    pub fn backspace(&self, before: &str) -> Option<Change> {
        let last = self.last.as_ref().filter(|last| before.ends_with(&last.insert))?;
        Some(Change { remove: last.insert.clone(), insert: format!("{} ", last.remove) })
    }

    /// Call after a change from [`Self::space`] or [`Self::accept`] was made.
    pub fn fixed(&mut self, change: Change) {
        self.moved_on();
        self.last = Some(Change { remove: change.remove.trim_end().to_owned(), ..change });
    }

    /// Call after a change from [`Self::backspace`] was made. That word is not fixed again.
    pub fn undone(&mut self) {
        self.refused.extend(self.last.take().map(|last| last.remove));
    }

    /// Keeps a change from [`Self::space`] until the person takes it, while the space is typed.
    pub fn offer(&mut self, change: Change) {
        self.moved_on();
        self.offer = Some(change);
    }

    /// The offered change, if the cursor is still right behind that word.
    pub fn accept(&self, before: &str) -> Option<Change> {
        let offer = self.offer.as_ref()?;
        let remove = format!("{} ", offer.remove);
        before.ends_with(&remove).then(|| Change { remove, insert: offer.insert.clone() })
    }

    /// Call for every other key: a fix can only be undone, or taken, right after it.
    pub fn moved_on(&mut self) {
        self.last = None;
        self.offer = None;
    }

    /// Call for keys that go somewhere else, such as Enter and the arrows.
    pub fn left(&mut self) {
        self.moved_on();
        self.erased = None;
    }

    /// Call before a Backspace erases, when noticing is on.
    pub fn erasing(&mut self, before: &str) {
        if self.erased.is_some() {
            return;
        }
        let text = before.trim_end();
        let (lead, word) = last_word(text);
        if !word.is_empty() {
            let (lead, word) = (lead.to_owned(), word.to_owned());
            self.erased = Some(Erased { lead, word, finished: text.len() < before.len() });
        }
    }

    /// Call before a Space is typed, when noticing is on: the mistake that was just fixed by hand and the
    /// word it became, such as `teh` and `the`.
    pub fn noticed(&mut self, dictionary: &dyn Dictionary, before: &str) -> Option<(String, String)> {
        let erased = self.erased.take()?;
        let (lead, word) = last_word(before);
        // The same place. Only the end of the line is known, so the shorter one decides.
        let same = !(lead.is_empty() ^ erased.lead.is_empty())
            && (lead.ends_with(&erased.lead) || erased.lead.ends_with(lead));
        let (typed, word) = (plain_word(&erased.word), plain_word(word));
        let (from, to): (Vec<char>, Vec<char>) = (typed.chars().collect(), word.chars().collect());
        // Half a word that was erased and typed on is no mistake.
        let whole = erased.finished || from.len() == to.len();
        let letters = from.iter().chain(&to).all(|c| c.is_alphabetic() || *c == '\'');
        if !same || !whole || !letters || typed == word || from.len().min(to.len()) < SHORTEST {
            return None;
        }
        let differences =
            align(&to, &from, false).iter().filter(|op| !matches!(op, Op::Match { .. })).count();
        let fixed =
            differences <= MOST_DIFFERENCES && !is_word(dictionary, &typed) && is_word(dictionary, &word);
        fixed.then_some((typed, word))
    }
}
