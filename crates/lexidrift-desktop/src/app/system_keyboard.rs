//! The settings of the system keyboard, which runs outside this app.

use super::{App, Screen};
use crate::store::Store;
use crate::tray::Tray;
use lexidrift_core::keyboard::{KeyboardMode, KeyboardSettings};
use lexidrift_core::profile::Profile;
use lexidrift_i18n::id;

/// The keyboard settings screen.
pub struct KeyboardScreen {
    pub settings: KeyboardSettings,
    /// The program name being typed.
    pub program: String,
    /// Asking whether everything it collected should go.
    pub deleting: bool,
}

#[derive(Debug, Clone)]
pub enum KeyboardChange {
    Mode(KeyboardMode),
    /// Turns fixing common typos on or off.
    FixTypos,
    /// Turns suggesting on or off.
    Suggest,
    /// Turns keeping misspelled words on or off.
    KeepMisspelled,
    /// Whether to ask the model too.
    UseModel(bool),
    /// Turns keeping the words before a correction on or off.
    KeepSentences,
    Program(String),
    AddProgram,
    RemoveProgram(String),
    OpenFolder,
    /// Asks first, or stops asking.
    AskDelete(bool),
    /// Deletes everything the keyboard collected.
    Delete,
}

impl App {
    pub(super) fn open_keyboard(&mut self) {
        self.menu = None;
        if let Screen::Typing(_) = &self.screen {
            self.finish_round();
        }
        let settings = self.keyboard_settings();
        self.screen = Screen::Keyboard(KeyboardScreen { settings, program: String::new(), deleting: false });
    }

    /// Also from the icon by the clock, so on any screen.
    pub(super) fn change_keyboard(&mut self, change: KeyboardChange) {
        match change {
            KeyboardChange::OpenFolder => return self.open_folder(),
            KeyboardChange::Delete => return self.forget_keyboard(),
            _ => {}
        }
        let mut settings = self.keyboard_settings();
        let screen = if let Screen::Keyboard(screen) = &mut self.screen { Some(screen) } else { None };
        let mut added = false;
        match (change, &screen) {
            (KeyboardChange::Mode(mode), _) => settings.mode = mode,
            (KeyboardChange::FixTypos, _) => settings.fix_typos = !settings.fix_typos,
            (KeyboardChange::Suggest, _) => settings.suggest = !settings.suggest,
            (KeyboardChange::KeepMisspelled, _) => settings.keep_misspelled = !settings.keep_misspelled,
            (KeyboardChange::UseModel(yes), _) => settings.use_model = yes,
            (KeyboardChange::KeepSentences, _) => settings.keep_sentences = !settings.keep_sentences,
            (KeyboardChange::RemoveProgram(name), _) => settings.off_in.retain(|p| *p != name),
            (KeyboardChange::AddProgram, Some(screen)) if settings.turn_off_in(&screen.program) => {
                added = true
            }
            (KeyboardChange::AddProgram | KeyboardChange::OpenFolder | KeyboardChange::Delete, _) => return,
            (KeyboardChange::AskDelete(ask), _) => {
                if let Some(screen) = screen {
                    screen.deleting = ask;
                }
                return;
            }
            (KeyboardChange::Program(name), _) => {
                if let Some(screen) = screen {
                    screen.program = name;
                }
                return;
            }
        }
        if let Some(screen) = screen {
            if added {
                screen.program.clear();
            }
            screen.settings = settings.clone();
        }
        self.save_keyboard(&settings);
        self.update_model();
    }

    fn open_folder(&mut self) {
        if let Some(Err(e)) = self.store.as_ref().map(|s| crate::print::pdf::open(s.dir())) {
            self.notice = self.problem(id::DATA_FOLDER_FAILED, &e);
        }
    }

    /// Also forgets the corrections that came from it, and learns again from the rounds alone.
    fn forget_keyboard(&mut self) {
        let Some(store) = self.store.clone() else { return };
        if let Screen::Keyboard(screen) = &mut self.screen {
            screen.deleting = false;
        }
        self.keyboards.clear();
        self.model = None;
        let deleted = store.forget_keyboard().and_then(|()| store.save_profile(&Profile::new(vec![])));
        self.notice = match deleted {
            Ok(()) => Some(self.words().text(id::DATA_DELETED).to_owned()),
            Err(e) => self.problem(id::DATA_DELETE_FAILED, &e),
        };
        self.learn();
        self.update_model();
    }

    /// Shows or takes away the icon by the clock, in the language in use.
    pub(super) fn update_tray(&mut self) {
        // The old one goes first, so there are never two.
        self.tray = None;
        // Tests would put real icons by the clock.
        if crate::HAS_KEYBOARD && self.settings.close_to_tray && !cfg!(test) {
            match Tray::new(self.words(), &self.keyboard_settings()) {
                Ok(tray) => self.tray = Some(tray),
                Err(e) => self.notice = self.problem(id::NOTICE_NO_TRAY, &e),
            }
        }
    }

    pub(super) fn keyboard_settings(&self) -> KeyboardSettings {
        self.store.as_ref().map(Store::load_keyboard).unwrap_or_default()
    }

    fn save_keyboard(&mut self, settings: &KeyboardSettings) {
        if let Some(Err(e)) = self.store.as_ref().map(|s| s.save_keyboard(settings)) {
            self.notice = self.problem(id::NOTICE_SETTINGS_UNSAVED, &e);
        }
        if let Some(tray) = &self.tray {
            tray.show(self.words(), settings);
        }
    }
}
