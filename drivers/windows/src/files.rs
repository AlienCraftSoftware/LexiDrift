//! The person's files in the LexiDrift folder: `profile.json` and `keyboard.json`, read again when they
//! change, and `noticed.json`, `feedback.jsonl`, `misspelled.json`, `speed.json` and
//! `usage.json`, which this keyboard writes.
//!
//! Programs from the Store may not see that folder. There the keyboard only types.

use lexidrift_core::feedback::Correction;
use lexidrift_core::keyboard::{KeyboardSettings, Noticed};
use lexidrift_core::profile::{KeyboardProfile, Profile};
use lexidrift_core::speed::Speed;
use lexidrift_core::usage::Usage;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::time::SystemTime;
use windows::Win32::System::SystemInformation::GetLocalTime;

/// A file that is only read again after it changed.
struct Watched<T> {
    path: PathBuf,
    /// `None` before the first look. The file itself may be missing.
    changed: Option<Option<SystemTime>>,
    value: T,
    read: fn(Option<&str>) -> T,
}

impl<T: Default> Watched<T> {
    fn new(path: PathBuf, read: fn(Option<&str>) -> T) -> Self {
        Self { path, changed: None, value: T::default(), read }
    }

    fn get(&mut self) -> &T {
        let changed = fs::metadata(&self.path).and_then(|m| m.modified()).ok();
        if self.changed != Some(changed) {
            self.changed = Some(changed);
            let text = changed.map(|_| fs::read_to_string(&self.path).unwrap_or_default());
            self.value = (self.read)(text.as_deref());
        }
        &self.value
    }
}

pub struct Files {
    folder: PathBuf,
    settings: Watched<KeyboardSettings>,
    keyboards: Watched<Vec<KeyboardProfile>>,
}

impl Files {
    pub fn new(folder: PathBuf) -> Self {
        // A missing or damaged profile means no corrections, never old ones.
        let keyboards = |json: Option<&str>| {
            json.and_then(|json| Profile::parse(json).ok()).map(|p| p.keyboards).unwrap_or_default()
        };
        Self {
            settings: Watched::new(folder.join("keyboard.json"), KeyboardSettings::read),
            keyboards: Watched::new(folder.join("profile.json"), keyboards),
            folder,
        }
    }

    /// Word lists the person added.
    pub fn dictionaries(&self) -> PathBuf {
        self.folder.join("dictionaries")
    }

    pub fn settings(&mut self) -> &KeyboardSettings {
        self.settings.get()
    }

    /// What was learned for a language, or `None` when there is nothing to correct.
    pub fn keyboard(&mut self, lang: &str) -> Option<&KeyboardProfile> {
        let known = |k: &&KeyboardProfile| k.lang == lang && !(k.words.is_empty() && k.letters.is_empty());
        self.keyboards.get().iter().find(known)
    }

    /// Adds one word pair that the person fixed.
    pub fn notice(&self, lang: &str, typed: String, word: String) -> Option<()> {
        let day = today()?;
        self.update("noticed", |noticed: &mut Noticed| noticed.add(lang, typed, word, day))
    }

    /// Adds a misspelled word, with a guess of what was meant.
    pub fn misspelled(&self, lang: &str, typed: String, guess: String) -> Option<()> {
        let day = today()?;
        self.update("misspelled", |words: &mut Noticed| words.add(lang, typed, guess, day))
    }

    /// Adds one correction of a correction, or of a real word.
    pub fn correct(&self, correction: &Correction) -> Option<()> {
        let turn = File::create(self.folder.join("feedback.lock")).ok()?;
        turn.try_lock().ok()?;
        let line = serde_json::to_string(correction).ok()? + "\n";
        let mut file =
            File::options().create(true).append(true).open(self.folder.join("feedback.jsonl")).ok()?;
        file.write_all(line.as_bytes()).ok()
    }

    /// Adds what was counted since the last time.
    pub fn count(&self, more: &Usage) -> Option<()> {
        self.update("usage", |usage: &mut Usage| usage.merge(more))
    }

    /// Adds how long things took since the last time.
    pub fn time(&self, more: &Speed) -> Option<()> {
        self.update("speed", |speed: &mut Speed| speed.merge(more))
    }

    /// Changes one file. Several programs may do this at once, so they take turns; when another one is busy
    /// this change is let go, because nobody should wait for it while typing.
    fn update<T>(&self, name: &str, change: impl FnOnce(&mut T)) -> Option<()>
    where
        T: Default + Serialize + DeserializeOwned,
    {
        let turn = File::create(self.folder.join(format!("{name}.lock"))).ok()?;
        turn.try_lock().ok()?;
        let path = self.folder.join(format!("{name}.json"));
        let mut value: T = match fs::read_to_string(&path) {
            // A damaged file is left as it is.
            Ok(json) => serde_json::from_str(&json).ok()?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => T::default(),
            Err(_) => return None,
        };
        change(&mut value);
        let draft = path.with_extension("json.tmp");
        fs::write(&draft, serde_json::to_string_pretty(&value).ok()?).ok()?;
        fs::rename(draft, path).ok()
    }
}

/// Today where the person is, such as `2026-12-29`.
pub fn date() -> String {
    // SAFETY: only reads the clock.
    let now = unsafe { GetLocalTime() };
    format!("{:04}-{:02}-{:02}", now.wYear, now.wMonth, now.wDay)
}

fn today() -> Option<u64> {
    Some(SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs() / (24 * 60 * 60))
}

/// Where the LexiDrift app saves everything.
pub fn standard_folder() -> PathBuf {
    std::env::home_dir().unwrap_or_default().join("LexiDrift")
}
