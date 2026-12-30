//! Everything saved on this computer. One folder, plain text files, nothing sent anywhere.

use lexidrift_core::keyboard::{KeyboardSettings, Noticed};
use lexidrift_core::profile::Profile;
use lexidrift_core::record::{Cue, Input, SCHEMA, Session, SessionHeader, Source, Trial};
use lexidrift_core::speed::Speed;
use lexidrift_core::theme::{Accent, ModeChoice};
use lexidrift_core::usage::Usage;
use lexidrift_i18n::AUTO;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub layout: String,
    /// `None` mixes them.
    pub source: Option<Source>,
    pub cue: Option<Cue>,
    pub voice_speed: f32,
    pub text_size: f32,
    pub mode: ModeChoice,
    pub accent: Accent,
    /// A language code, or `auto` for the computer's language.
    pub language: String,
    /// Closing the window only hides it, and an icon by the clock brings it back.
    pub close_to_tray: bool,
    /// Language to the user's current book.
    pub books: BTreeMap<String, Book>,
}

/// A pasted text and the next line to practise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub file: String,
    pub next: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            layout: "en-us-qwerty".to_owned(),
            source: None,
            cue: None,
            voice_speed: 1.0,
            text_size: 36.0,
            mode: ModeChoice::default(),
            accent: Accent::default(),
            language: AUTO.to_owned(),
            close_to_tray: true,
            books: BTreeMap::new(),
        }
    }
}

#[derive(Clone)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn open(dir: PathBuf) -> Result<Self, String> {
        for sub in ["sessions", "books", "reports"] {
            let path = dir.join(sub);
            fs::create_dir_all(&path).map_err(|e| describe(&path, &e))?;
        }
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    /// `Ok(None)` when there are no settings yet.
    pub fn load_settings(&self) -> Result<Option<Settings>, String> {
        let path = self.settings_path();
        match fs::read_to_string(&path) {
            Ok(json) => serde_json::from_str(&json).map(Some).map_err(|e| describe(&path, &e)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(describe(&path, &e)),
        }
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        replace_json(&self.settings_path(), settings)
    }

    /// What the person chose for the system keyboard, read the same way as the keyboard does.
    pub fn load_keyboard(&self) -> KeyboardSettings {
        match fs::read_to_string(self.dir.join("keyboard.json")) {
            Err(e) if e.kind() == ErrorKind::NotFound => KeyboardSettings::read(None),
            text => KeyboardSettings::read(Some(&text.unwrap_or_default())),
        }
    }

    pub fn save_keyboard(&self, settings: &KeyboardSettings) -> Result<(), String> {
        replace_json(&self.dir.join("keyboard.json"), settings)
    }

    /// The words the system keyboard noticed. It writes them only in the modes that learn.
    pub fn load_noticed(&self) -> Noticed {
        let text = fs::read_to_string(self.dir.join("noticed.json")).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    /// The corrections of corrections, one a line. The system keyboard adds them in the modes that learn.
    pub fn load_feedback(&self) -> String {
        fs::read_to_string(self.dir.join("feedback.jsonl")).unwrap_or_default()
    }

    /// When a correction was added last.
    pub fn feedback_changed(&self) -> Option<SystemTime> {
        fs::metadata(self.dir.join("feedback.jsonl")).and_then(|m| m.modified()).ok()
    }

    /// Misspelled words the system keyboard kept, with a guess. Only when the person wants that.
    pub fn load_misspelled(&self) -> Noticed {
        let text = fs::read_to_string(self.dir.join("misspelled.json")).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    /// What the system keyboard counted.
    pub fn load_usage(&self) -> Usage {
        let text = fs::read_to_string(self.dir.join("usage.json")).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn load_speed(&self) -> Speed {
        let text = fs::read_to_string(self.speed_path()).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    /// Adds how long things took. Let go when the keyboard is writing: it is only a measurement.
    pub fn add_speed(&self, more: &Speed) -> Option<()> {
        let path = self.speed_path();
        let turn = File::create(path.with_extension("lock")).ok()?;
        turn.try_lock().ok()?;
        let mut speed = self.load_speed();
        speed.merge(more);
        replace_json(&path, &speed).ok()
    }

    fn speed_path(&self) -> PathBuf {
        self.dir.join("speed.json")
    }

    /// Deletes everything the system keyboard collected. The rounds stay.
    pub fn forget_keyboard(&self) -> Result<(), String> {
        for file in ["noticed.json", "misspelled.json", "usage.json", "speed.json", "feedback.jsonl"] {
            let path = self.dir.join(file);
            if !path.exists() {
                continue;
            }
            // The keyboard takes the same turn before it writes.
            let lock = path.with_extension("lock");
            let turn = fs::File::create(&lock).map_err(|e| describe(&lock, &e))?;
            turn.lock().map_err(|e| describe(&lock, &e))?;
            fs::remove_file(&path).map_err(|e| describe(&path, &e))?;
        }
        // Models refined on those corrections know them too.
        let own = self.dir.join("model");
        if own.exists() {
            fs::remove_dir_all(&own).map_err(|e| describe(&own, &e))?;
        }
        Ok(())
    }

    /// Writes the mistake map for other programs. It is rebuilt from the sessions every time.
    pub fn save_map(&self, map: &impl Serialize) -> Result<(), String> {
        replace_json(&self.dir.join("map.json"), map)
    }

    /// Writes the personal corrections, for the corrector and a system keyboard.
    pub fn save_profile(&self, profile: &Profile) -> Result<(), String> {
        replace_json(&self.dir.join("profile.json"), profile)
    }

    /// All readable sessions, and a message for each file that is not.
    pub fn load_sessions(&self) -> (Vec<Session>, Vec<String>) {
        let dir = self.dir.join("sessions");
        let mut paths: Vec<PathBuf> = match fs::read_dir(&dir) {
            Ok(entries) => entries.filter_map(|e| Some(e.ok()?.path())).collect(),
            Err(e) => return (Vec::new(), vec![describe(&dir, &e)]),
        };
        paths.retain(|p| p.extension().is_some_and(|e| e == "jsonl"));
        paths.sort();
        let (mut sessions, mut problems) = (Vec::new(), Vec::new());
        for path in paths {
            match fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|s| Session::parse(&s)) {
                Ok(session) => sessions.push(session),
                Err(e) => problems.push(describe(&path, &e)),
            }
        }
        (sessions, problems)
    }

    pub fn create_session(&self, now: &jiff::Zoned) -> Result<SessionFile, String> {
        let (path, mut file) = self.create_new("sessions", now, "jsonl")?;
        let header = SessionHeader {
            schema: SCHEMA,
            started_ms: now.timestamp().as_millisecond().unsigned_abs(),
            app: concat!("lexidrift-desktop ", env!("CARGO_PKG_VERSION")).to_owned(),
            input: Input::Keyboard,
        };
        write_line(&mut file, &header).map_err(|e| describe(&path, &e))?;
        Ok(SessionFile { path, file })
    }

    /// Saves pasted lines and returns the file name.
    pub fn save_book(&self, lines: &[String], now: &jiff::Zoned) -> Result<String, String> {
        let (path, mut file) = self.create_new("books", now, "txt")?;
        file.write_all((lines.join("\n") + "\n").as_bytes()).map_err(|e| describe(&path, &e))?;
        Ok(path.file_name().unwrap_or_default().to_string_lossy().into_owned())
    }

    /// Saves a report to read or print, and returns its path.
    pub fn save_report(&self, report: &[u8], ext: &str, now: &jiff::Zoned) -> Result<PathBuf, String> {
        let (path, mut file) = self.create_new("reports", now, ext)?;
        file.write_all(report).map_err(|e| describe(&path, &e))?;
        Ok(path)
    }

    pub fn load_book(&self, book: &Book) -> Result<Vec<String>, String> {
        let path = self.dir.join("books").join(&book.file);
        let text = fs::read_to_string(&path).map_err(|e| describe(&path, &e))?;
        Ok(text.lines().filter(|l| !l.is_empty()).map(str::to_owned).collect())
    }

    /// A new file named after the time. Never replaces an existing one.
    fn create_new(&self, sub: &str, now: &jiff::Zoned, ext: &str) -> Result<(PathBuf, File), String> {
        let stamp = now.strftime("%Y%m%d-%H%M%S").to_string();
        for n in 0..100 {
            let name = if n == 0 { format!("{stamp}.{ext}") } else { format!("{stamp}-{n}.{ext}") };
            let path = self.dir.join(sub).join(name);
            match OpenOptions::new().append(true).create_new(true).open(&path) {
                Ok(file) => return Ok((path, file)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(e) => return Err(describe(&path, &e)),
            }
        }
        Err(format!("could not name a new file for {stamp}"))
    }
}

pub struct SessionFile {
    path: PathBuf,
    file: File,
}

impl SessionFile {
    /// Saves one line at once, so stopping at any moment loses at most the line being typed.
    pub fn append(&mut self, trial: &Trial) -> Result<(), String> {
        write_line(&mut self.file, trial).map_err(|e| describe(&self.path, &e))
    }
}

/// Writes beside the file and renames, so a crash cannot leave half of it.
fn replace_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let draft = path.with_extension("json.tmp");
    fs::write(&draft, json).and_then(|()| fs::rename(&draft, path)).map_err(|e| describe(path, &e))
}

fn write_line(file: &mut File, value: &impl Serialize) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    file.write_all(&line)?;
    file.sync_data()
}

fn describe(path: &Path, error: &dyn std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_sessions_and_books_come_back_as_saved() {
        let dir = std::env::temp_dir().join(format!("lexidrift-test-{}", std::process::id()));
        let store = Store::open(dir.clone()).unwrap();
        assert_eq!(store.load_settings(), Ok(None));
        let settings = Settings { cue: Some(Cue::Hear), ..Settings::default() };
        store.save_settings(&settings).unwrap();
        assert_eq!(store.load_settings(), Ok(Some(settings)));

        let now = jiff::Zoned::now();
        let trial = Trial {
            round: 0,
            line: 0,
            layout: "ar-windows-101".into(),
            source: Source::Words,
            cue: Cue::See,
            target: "سلام".into(),
            typed: "سلم".into(),
            shown_ms: 1,
            duration_us: 2,
            replays: 0,
            speech: vec![],
            keys: vec![],
        };
        store.create_session(&now).unwrap().append(&trial).unwrap();
        // The same second must give a second file, not overwrite the first.
        store.create_session(&now).unwrap().append(&trial).unwrap();
        fs::write(dir.join("sessions/broken.jsonl"), "nonsense\n").unwrap();
        let (sessions, problems) = store.load_sessions();
        assert_eq!((sessions.len(), problems.len()), (2, 1));
        assert_eq!(sessions[0].trials, [trial]);

        let lines = vec!["one".to_owned(), "two".to_owned()];
        let file = store.save_book(&lines, &now).unwrap();
        assert_eq!(store.load_book(&Book { file, next: 0 }), Ok(lines));
        fs::remove_dir_all(dir).unwrap();
    }
}
