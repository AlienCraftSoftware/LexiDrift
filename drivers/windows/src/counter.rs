//! Counts what is typed, and saves the numbers now and then. It never holds the text.

use crate::files::{Files, date};
use lexidrift_core::live::Word;
use lexidrift_core::usage::{Counts, Pace, Usage};
use std::time::{Duration, Instant};

/// Writing at every word would be a lot of work for the disk.
const SAVE_EVERY: Duration = Duration::from_secs(20);

pub struct Counter {
    started: Instant,
    saved: Instant,
    pace: Pace,
    /// Not saved yet.
    new: Usage,
    /// Of the last word.
    lang: String,
}

impl Default for Counter {
    fn default() -> Self {
        let now = Instant::now();
        Self { started: now, saved: now, pace: Pace::default(), new: Usage::default(), lang: String::new() }
    }
}

impl Counter {
    /// A key was pressed. `types` is false for Space.
    pub fn key(&mut self, types: bool) {
        self.pace.key(self.started.elapsed().as_millis() as u64, types);
    }

    /// The person went somewhere else.
    pub fn left(&mut self) {
        self.pace.left();
    }

    /// Space ended a word. False when it does not count: pasted, or Windows asked twice.
    pub fn word(&mut self, lang: &str, word: &Word, fixed_by_you: bool) -> bool {
        lang.clone_into(&mut self.lang);
        let time = self.pace.word(word.characters);
        let mut counts = Counts { fixed_by_you: u64::from(fixed_by_you), ..Counts::default() };
        counts.misspelled = u64::from(word.fixed_early);
        if let Some(typing_ms) = time {
            counts.words = 1;
            counts.characters = word.characters as u64 + 1;
            counts.typing_ms = typing_ms;
            counts.misspelled += u64::from(word.misspelled);
        }
        self.new.add(&date(), lang, counts);
        time.is_some()
    }

    /// The keyboard changed the last word, or the person took that back.
    pub fn change(&mut self, count: fn(&mut Counts)) {
        let mut counts = Counts::default();
        count(&mut counts);
        self.new.add(&date(), &self.lang, counts);
    }

    pub fn save_sometimes(&mut self, files: &Files) {
        if self.saved.elapsed() >= SAVE_EVERY {
            self.save(files);
        }
    }

    /// What cannot be saved now is kept for the next time.
    pub fn save(&mut self, files: &Files) {
        if !self.new.days.is_empty() && files.count(&self.new).is_some() {
            self.new = Usage::default();
        }
        self.saved = Instant::now();
    }
}
