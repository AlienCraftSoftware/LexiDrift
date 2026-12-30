//! The person's files in the LexiDrift folder: `profile.json` and `keyboard.json`, read again when they
//! change, and `noticed.json`, which this keyboard writes.
//!
//! Programs from the Store may not see that folder. There the keyboard only types.

use lexidrift_core::keyboard::{KeyboardSettings, Noticed};
use lexidrift_core::profile::{KeyboardProfile, Profile};
use std::fs::{self, File};
use std::path::PathBuf;
use std::time::SystemTime;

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

    /// Adds one word pair. Several programs may do this at once, so it takes turns; when another one is
    /// busy this pair is let go, because nobody should wait for it while typing.
    pub fn notice(&self, lang: &str, typed: String, word: String) -> Option<()> {
        let turn = File::create(self.folder.join("noticed.lock")).ok()?;
        turn.try_lock().ok()?;
        let path = self.folder.join("noticed.json");
        let mut noticed: Noticed = match fs::read_to_string(&path) {
            // A damaged file is left as it is.
            Ok(json) => serde_json::from_str(&json).ok()?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Noticed::default(),
            Err(_) => return None,
        };
        noticed.add(lang, typed, word, today()?);
        let draft = path.with_extension("json.tmp");
        fs::write(&draft, serde_json::to_string_pretty(&noticed).ok()?).ok()?;
        fs::rename(draft, path).ok()
    }
}

fn today() -> Option<u64> {
    Some(SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs() / (24 * 60 * 60))
}

/// Where the LexiDrift app saves everything.
pub fn standard_folder() -> PathBuf {
    std::env::home_dir().unwrap_or_default().join("LexiDrift")
}
