//! The icon by the clock, on the systems that have one, and the names of the modes in its menu.

#[cfg(windows)]
mod icon;
#[cfg(not(windows))]
#[path = "none.rs"]
mod icon;

pub use icon::Tray;
use lexidrift_core::keyboard::KeyboardMode;
use lexidrift_i18n::id;

pub fn mode_name(mode: KeyboardMode) -> lexidrift_i18n::Text {
    match mode {
        KeyboardMode::Off => id::KEYBOARD_OFF,
        KeyboardMode::Learning => id::KEYBOARD_LEARNING,
        KeyboardMode::Assistive => id::KEYBOARD_ASSISTIVE,
        KeyboardMode::Both => id::KEYBOARD_BOTH,
    }
}
