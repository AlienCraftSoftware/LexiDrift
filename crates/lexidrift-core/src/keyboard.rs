//! What a person chose for the system keyboard, and what it noticed. The app writes the first and reads
//! the second; the drivers do the opposite.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardMode {
    /// Only types. Suggesting was a mode once; those files count as off, so nothing starts by itself.
    #[serde(alias = "suggest")]
    Off,
    /// Notices words the person goes back to and fixes. Changes nothing.
    Learning,
    /// Fixes words.
    #[default]
    Assistive,
    /// Fixes words, and notices what the person fixes.
    Both,
}

impl KeyboardMode {
    pub const ALL: [Self; 4] = [Self::Off, Self::Learning, Self::Assistive, Self::Both];

    pub fn learns(self) -> bool {
        matches!(self, Self::Learning | Self::Both)
    }

    pub fn fixes(self) -> bool {
        matches!(self, Self::Assistive | Self::Both)
    }
}

/// Saved as `keyboard.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyboardSettings {
    pub mode: KeyboardMode,
    /// Also fixes common typos that are not a habit of this person.
    pub fix_typos: bool,
    /// Offers a fix for any other word that looks wrong, and makes it only when asked. Works beside every
    /// mode but Off.
    pub suggest: bool,
    /// In the modes that learn, also keeps misspelled words with a guess of what was meant.
    pub keep_misspelled: bool,
    /// Also asks the model. The habits always come first.
    pub use_model: bool,
    /// In the modes that learn, keeps the words before a correction with it.
    pub keep_sentences: bool,
    /// Programs where the keyboard is always off, by file name: `code.exe`.
    pub off_in: Vec<String>,
}

impl Default for KeyboardSettings {
    fn default() -> Self {
        Self {
            mode: KeyboardMode::default(),
            fix_typos: true,
            suggest: true,
            keep_misspelled: false,
            use_model: false,
            keep_sentences: false,
            off_in: Vec::new(),
        }
    }
}

impl KeyboardSettings {
    /// `None` when there is no file yet. A damaged file switches the keyboard off: it may have said so.
    pub fn read(json: Option<&str>) -> Self {
        let Some(json) = json else { return Self::default() };
        serde_json::from_str(json).unwrap_or(Self { mode: KeyboardMode::Off, ..Self::default() })
    }

    pub fn mode_in(&self, program: &str) -> KeyboardMode {
        if self.off_in.contains(&program.to_lowercase()) { KeyboardMode::Off } else { self.mode }
    }

    /// Adds a program the way people write it: `Code` or `code.exe`. False when it is no file name.
    pub fn turn_off_in(&mut self, program: &str) -> bool {
        let name = program.trim().to_lowercase();
        if name.is_empty() || name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
            return false;
        }
        let name = if name.ends_with(".exe") { name } else { name + ".exe" };
        if !self.off_in.contains(&name) {
            self.off_in.push(name);
        }
        true
    }
}

/// Words the person fixed themselves in other programs. Saved as `noticed.json`: only these word pairs and
/// how often, never the text around them.
///
/// `misspelled.json` has the same form for words that were not in the word list, with a guess. Nothing learns
/// from those yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Noticed {
    pub words: Vec<NoticedWord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticedWord {
    pub lang: String,
    pub typed: String,
    pub word: String,
    pub count: usize,
    /// On how many different days.
    pub days: usize,
    /// The latest one, counted from 1970.
    pub last_day: u64,
}

impl Noticed {
    pub fn add(&mut self, lang: &str, typed: String, word: String, day: u64) {
        let same = |w: &&mut NoticedWord| w.lang == lang && w.typed == typed && w.word == word;
        if let Some(known) = self.words.iter_mut().find(same) {
            known.count += 1;
            known.days += usize::from(known.last_day != day);
            known.last_day = day;
        } else {
            let lang = lang.to_owned();
            self.words.push(NoticedWord { lang, typed, word, count: 1, days: 1, last_day: day });
        }
    }
}
