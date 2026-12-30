//! The settings of the system keyboard, which runs outside this app.

use super::App;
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
    Spelling(bool),
    Program(String),
    AddProgram,
    RemoveProgram(String),
}

impl App {
    pub(super) fn open_keyboard(&mut self) {
        let settings = self.store.as_ref().map(crate::store::Store::load_keyboard).unwrap_or_default();
        self.screen = super::Screen::Keyboard(KeyboardScreen { settings, program: String::new() });
    }

    pub(super) fn change_keyboard(&mut self, change: KeyboardChange) {
        let super::Screen::Keyboard(screen) = &mut self.screen else { return };
        match change {
            KeyboardChange::Program(name) => {
                screen.program = name;
                return;
            }
            KeyboardChange::Mode(mode) => screen.settings.mode = mode,
            KeyboardChange::Spelling(on) => screen.settings.spelling = on,
            KeyboardChange::AddProgram => {
                if screen.settings.turn_off_in(&screen.program) {
                    screen.program.clear();
                }
            }
            KeyboardChange::RemoveProgram(name) => screen.settings.off_in.retain(|p| *p != name),
        }
        if let Some(Err(e)) = self.store.as_ref().map(|s| s.save_keyboard(&screen.settings)) {
            self.notice = self.problem(id::NOTICE_SETTINGS_UNSAVED, &e);
        }
    }
}
