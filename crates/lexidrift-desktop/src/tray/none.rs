//! There is no icon by the clock here yet, so closing the window ends the app.

use lexidrift_core::keyboard::KeyboardSettings;
use lexidrift_i18n::Translator;

/// Never made.
pub enum Tray {}

impl Tray {
    pub fn new(_: Translator, _: &KeyboardSettings) -> Result<Self, String> {
        Err(String::new())
    }

    pub fn show(&self, _: Translator, _: &KeyboardSettings) {
        match *self {}
    }
}
