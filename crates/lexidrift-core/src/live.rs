//! Fixing words while someone types. Every keyboard driver uses this, so all of them behave the same:
//! Space fixes the word before the cursor, and Backspace right after it brings back what was typed.
//!
//! It keeps no record of typing. In memory are the last fix, the word being erased, and the words whose fix
//! was refused, until the program closes.

use crate::align::{Op, align};
use crate::correct::{Corrector, Dictionary, is_word, like, spelling};
use crate::feedback::Correction;
use crate::keyboard::KeyboardMode;
use crate::map::plain_word;
use crate::profile::KeyboardProfile;
use crate::text::is_punctuation;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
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

/// A word to look up with the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub lang: String,
    pub before: String,
    /// In small letters.
    pub typed: String,
    /// The word list knows it.
    pub is_word: bool,
}

/// What to do with a word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Sure enough to change it into this.
    Change(String),
    /// Only suggest this.
    Suggest(String),
    /// Better not touch it.
    Leave,
}

/// Knows which word was probably meant. `None` when it cannot tell, is not there, or is too slow.
///
/// Both the simple fixer for common typos and the model are one.
pub trait Model {
    fn fix(&self, question: &Question) -> Option<Answer>;
}

/// Everything that can help with a word.
#[derive(Clone, Copy)]
pub struct Help<'a> {
    pub lang: &'a str,
    pub keyboard: Option<&'a KeyboardProfile>,
    pub dictionary: &'a dyn Dictionary,
    /// Fixes common typos. The habits come first. `None` when the person turned it off.
    pub typos: Option<&'a dyn Model>,
    /// Only when the person turned it on. It weighs common typos too, so its answer counts, and `typos` is
    /// only used when it has none.
    pub model: Option<&'a dyn Model>,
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

/// What a fix comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    Habits,
    Typos,
    Model,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub act: Act,
    /// A mistake and the word it became, to be learned.
    pub noticed: Option<(String, String)>,
    /// What to count, in the modes that learn.
    pub word: Option<Word>,
    /// `None` for a guess from the word list, or when nothing changes.
    pub by: Option<By>,
    /// What the person's own correction teaches, in the modes that learn: a fix they took back, or a real
    /// word they replaced.
    pub correction: Option<Correction>,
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
    /// A fix that was just taken back. The next Space tells which word was right.
    taken_back: Option<TakenBack>,
}

#[derive(Debug)]
struct TakenBack {
    lead: String,
    typed: String,
    refused: String,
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
        help: Help,
        before: &str,
        after: Option<char>,
    ) -> Space {
        let dictionary = help.dictionary;
        let early = self.erased.as_ref().is_some_and(|erased| !erased.finished);
        let taken_back = self.taken_back.take();
        let (noticed, correction) = if mode.learns() {
            let fixed = self.fixed_by_hand(dictionary, before);
            let correction = taken_back.and_then(|t| t.correction(help.lang, dictionary, before));
            let correction = correction.or_else(|| fixed.as_ref().map(|f| f.correction(help.lang)));
            (fixed.filter(|f| !f.was_a_word).map(|f| (f.typed, f.word)), correction)
        } else {
            (None, None)
        };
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
            return Space { act: Act::Type, noticed, word, by: None, correction };
        }
        let own = help.keyboard.and_then(|k| self.space(&Corrector::new(k, dictionary), before, after));
        let ask = |helper: Option<&dyn Model>| self.ask(help, helper?, before, after);
        let found = own.map(|change| (change, By::Habits, true)).or_else(|| {
            let Some(said) = ask(help.model) else {
                let said = ask(help.typos)?;
                return Some((said.change?, By::Typos, said.sure));
            };
            let Some(change) = said.change else {
                // What the model holds back may still be right, above all for a word it never learned.
                let typo = ask(help.typos).filter(|_| !said.known)?;
                return Some((typo.change?, By::Typos, false));
            };
            let same = ask(help.typos).is_some_and(|typo| typo.change.as_ref() == Some(&change));
            let by = if same { By::Typos } else { By::Model };
            Some((change, by, said.sure))
        });
        let (act, by) = match found {
            Some((change, by, true)) if mode.fixes() => (Act::Fix(change), Some(by)),
            Some((change, by, _)) if suggest => (Act::Offer(change), Some(by)),
            None if suggest => (self.spelling(dictionary, before, after).map_or(Act::Type, Act::Offer), None),
            _ => (Act::Type, None),
        };
        Space { by, act, noticed, word, correction }
    }

    /// What Backspace should do instead of erasing. Then call [`Self::undone`].
    pub fn on_backspace(&mut self, mode: KeyboardMode, before: &str) -> Option<Change> {
        if mode == KeyboardMode::Off {
            return None;
        }
        let undo = self.backspace(before);
        if let (Some(change), true) = (&undo, mode.learns()) {
            self.taken_back = Some(TakenBack {
                lead: before[..before.len() - change.remove.len()].to_owned(),
                typed: change.insert.trim_end().to_owned(),
                refused: change.remove.trim_end().to_owned(),
            });
        }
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

    /// `None` when it cannot tell.
    fn ask(&self, help: Help, model: &dyn Model, before: &str, after: Option<char>) -> Option<Said> {
        let (lead, _) = last_word(before);
        let said = Cell::new(None);
        let change = self.replace(before, after, |word| {
            let core = word.trim_matches(is_punctuation);
            let typed = core.to_lowercase();
            let starts = lead.trim_end().is_empty() || lead.trim_end().ends_with(['.', '!', '?']);
            // A capital inside a sentence most likely means a name.
            if core.is_empty() || !core.chars().all(char::is_alphabetic) || core != typed && !starts {
                return None;
            }
            let known = is_word(help.dictionary, core) || is_word(help.dictionary, &typed);
            let (lang, before) = (help.lang.to_owned(), lead.to_owned());
            let answer = model.fix(&Question { lang, before, typed, is_word: known })?;
            said.set(Some((matches!(answer, Answer::Change(_)), known)));
            let (Answer::Change(right) | Answer::Suggest(right)) = answer else {
                return None;
            };
            // Two opinions: the word list has to know it too.
            let start = word.find(core).filter(|_| is_word(help.dictionary, &right))?;
            Some(format!("{}{}{}", &word[..start], like(core, &right), &word[start + core.len()..]))
        });
        said.get().map(|(sure, known)| Said { change, sure, known })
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
        self.taken_back = None;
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
        let fixed = self.fixed_by_hand(dictionary, before)?;
        (!fixed.was_a_word).then_some((fixed.typed, fixed.word))
    }

    fn fixed_by_hand(&mut self, dictionary: &dyn Dictionary, before: &str) -> Option<ByHand> {
        let erased = self.erased.take()?;
        let (lead, word) = last_word(before);
        let (typed, word) = (plain_word(&erased.word), plain_word(word));
        let (from, to): (Vec<char>, Vec<char>) = (typed.chars().collect(), word.chars().collect());
        // Half a word that was erased and typed on is no mistake.
        let whole = erased.finished || from.len() == to.len();
        if !same_place(lead, &erased.lead)
            || !whole
            || !is_letters(&typed)
            || !is_letters(&word)
            || typed == word
        {
            return None;
        }
        if from.len().min(to.len()) < SHORTEST {
            return None;
        }
        let differences =
            align(&to, &from, false).iter().filter(|op| !matches!(op, Op::Match { .. })).count();
        if differences > MOST_DIFFERENCES || !is_word(dictionary, &word) {
            return None;
        }
        Some(ByHand { was_a_word: is_word(dictionary, &typed), before: lead.to_owned(), typed, word })
    }
}

/// What a [`Model`] said about the word before the cursor.
struct Said {
    change: Option<Change>,
    /// Sure enough to make the change.
    sure: bool,
    /// The word list knows what was typed.
    known: bool,
}

/// A word the person erased and typed again.
struct ByHand {
    before: String,
    typed: String,
    word: String,
    was_a_word: bool,
}

impl ByHand {
    fn correction(&self, lang: &str) -> Correction {
        let (typed, right) = (self.typed.clone(), self.word.clone());
        Correction {
            lang: lang.to_owned(),
            before: self.before.trim_end().to_owned(),
            typed,
            right,
            refused: None,
        }
    }
}

impl TakenBack {
    /// `before` is the text at the next Space. The person kept their word, or typed another one there.
    fn correction(self, lang: &str, dictionary: &dyn Dictionary, before: &str) -> Option<Correction> {
        let (lead, word) = last_word(before);
        let (earlier, last) = last_word(lead.trim_end());
        let right = if same_place(lead, &self.lead)
            && (word == self.typed || is_word(dictionary, &plain_word(word)))
        {
            plain_word(word)
        } else if last == self.typed && same_place(earlier, &self.lead) {
            plain_word(last)
        } else {
            return None;
        };
        let (typed, refused) = (plain_word(&self.typed), plain_word(&self.refused));
        // Typing the same word again after all is a yes.
        if right == refused || ![&typed, &right, &refused].into_iter().all(|w| is_letters(w)) {
            return None;
        }
        let before = self.lead.trim_end().to_owned();
        Some(Correction { lang: lang.to_owned(), before, typed, right, refused: Some(refused) })
    }
}

/// Only the end of the line is known, so the shorter one decides.
fn same_place(a: &str, b: &str) -> bool {
    !(a.is_empty() ^ b.is_empty()) && (a.ends_with(b) || b.ends_with(a))
}

fn is_letters(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_alphabetic() || c == '\'')
}
