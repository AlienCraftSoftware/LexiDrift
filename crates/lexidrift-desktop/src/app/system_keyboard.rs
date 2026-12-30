//! The settings of the system keyboard, which runs outside this app.

use super::{App, Screen};
use crate::store::Store;
use crate::tray::Tray;
use lexidrift_core::keyboard::{KeyboardMode, KeyboardSettings};
use lexidrift_i18n::id;

/// The keyboard settings screen.
pub struct KeyboardScreen {
    pub settings: KeyboardSettings,
    /// The program name being typed.
    pub program: String,
}

#[derive(Debug, Clone)]
pub enum KeyboardChange {
    Mode(KeyboardMode),
    /// Turns suggesting on or off.
    Suggest,
    Program(String),
    AddProgram,
    RemoveProgram(String),
}

impl App {
    pub(super) fn open_keyboard(&mut self) {
        self.menu = None;
        if let Screen::Typing(_) = &self.screen {
            self.finish_round();
        }
        let settings = self.keyboard_settings();
        self.screen = Screen::Keyboard(KeyboardScreen { settings, program: String::new() });
    }

    /// Also from the icon by the clock, so on any screen.
    pub(super) fn change_keyboard(&mut self, change: KeyboardChange) {
        let mut settings = self.keyboard_settings();
        let screen = if let Screen::Keyboard(screen) = &mut self.screen { Some(screen) } else { None };
        let mut added = false;
        match (change, &screen) {
            (KeyboardChange::Mode(mode), _) => settings.mode = mode,
            (KeyboardChange::Suggest, _) => settings.suggest = !settings.suggest,
            (KeyboardChange::RemoveProgram(name), _) => settings.off_in.retain(|p| *p != name),
            (KeyboardChange::AddProgram, Some(screen)) if settings.turn_off_in(&screen.program) => {
                added = true
            }
            (KeyboardChange::AddProgram, _) => return,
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
