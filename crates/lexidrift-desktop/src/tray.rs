//! The icon by the clock. A click brings the window back. Its menu opens a screen, changes what the system keyboard
//! does, and ends the app.

use crate::app::{KeyboardChange, Message, Place};
use crate::outside;
use lexidrift_core::keyboard::{KeyboardMode, KeyboardSettings};
use lexidrift_i18n::{Text, Translator, id};
use std::sync::{Arc, Once};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

const OPEN: &str = "open";
const SUGGEST: &str = "suggest";
const QUIT: &str = "quit";

const PLACES: [(Place, Text); 4] = [
    (Place::Practice, id::TRAY_PRACTICE),
    (Place::Map, id::MAP_TITLE),
    (Place::Pad, id::PAD_TITLE),
    (Place::Options, id::OPTIONS_TITLE),
];

pub struct Tray {
    icon: TrayIcon,
    modes: Vec<(KeyboardMode, CheckMenuItem)>,
    suggest: CheckMenuItem,
}

impl Tray {
    /// Has to be made on the thread that draws the window.
    pub fn new(words: Translator, settings: &KeyboardSettings) -> Result<Self, String> {
        static LISTEN: Once = Once::new();
        LISTEN.call_once(|| {
            MenuEvent::set_event_handler(Some(Arc::new(|event: MenuEvent| {
                if let Some(message) = pressed(event.id.as_ref()) {
                    outside::send(message);
                }
            })));
            TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
                if is_click(&event) {
                    outside::send(Message::ShowWindow);
                }
            }));
        });
        let line = |name: &str, text: Text| MenuItem::with_id(name, words.text(text), true, None);
        let item = |mode: KeyboardMode| {
            CheckMenuItem::with_id(format!("{mode:?}"), words.text(mode_name(mode)), true, false, None)
        };
        let modes: Vec<_> = KeyboardMode::ALL.into_iter().map(|mode| (mode, item(mode))).collect();
        let suggest = words.text(id::KEYBOARD_SUGGEST);
        let suggest = CheckMenuItem::with_id(SUGGEST, suggest, true, false, None);
        let menu = Menu::new();
        let build = || -> tray_icon::menu::Result<()> {
            menu.append(&line(OPEN, id::TRAY_OPEN))?;
            menu.append(&PredefinedMenuItem::separator())?;
            for (place, text) in PLACES {
                menu.append(&line(&format!("{place:?}"), text))?;
            }
            menu.append(&PredefinedMenuItem::separator())?;
            // Says what the modes below are about.
            menu.append(&MenuItem::new(words.text(id::KEYBOARD_TITLE), false, None))?;
            for (_, item) in &modes {
                menu.append(item)?;
            }
            menu.append(&suggest)?;
            menu.append(&PredefinedMenuItem::separator())?;
            menu.append(&line(QUIT, id::TRAY_QUIT))
        };
        build().map_err(|e| e.to_string())?;
        let logo = image::load_from_memory(crate::LOGO).map_err(|e| e.to_string())?.into_rgba8();
        let (width, height) = logo.dimensions();
        let icon = Icon::from_rgba(logo.into_raw(), width, height).map_err(|e| e.to_string())?;
        let icon = TrayIconBuilder::new()
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build();
        let tray = Self { icon: icon.map_err(|e| e.to_string())?, modes, suggest };
        tray.show(words, settings);
        Ok(tray)
    }

    /// Marks what is on.
    pub fn show(&self, words: Translator, settings: &KeyboardSettings) {
        let mode = settings.mode;
        self.suggest.set_checked(settings.suggest);
        for (one, item) in &self.modes {
            item.set_checked(*one == mode);
        }
        let _ = self.icon.set_tooltip(Some(format!("LexiDrift: {}", words.text(mode_name(mode)))));
    }
}

/// The left button, when it is let go.
fn is_click(event: &TrayIconEvent) -> bool {
    matches!(
        event,
        TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
    )
}

fn pressed(name: &str) -> Option<Message> {
    match name {
        OPEN => Some(Message::ShowWindow),
        QUIT => Some(Message::Quit),
        SUGGEST => Some(Message::Keyboard(KeyboardChange::Suggest)),
        _ => {
            if let Some((place, _)) = PLACES.into_iter().find(|(p, _)| format!("{p:?}") == name) {
                return Some(Message::Go(place));
            }
            let mode = KeyboardMode::ALL.into_iter().find(|m| format!("{m:?}") == name)?;
            Some(Message::Keyboard(KeyboardChange::Mode(mode)))
        }
    }
}

pub fn mode_name(mode: KeyboardMode) -> lexidrift_i18n::Text {
    match mode {
        KeyboardMode::Off => id::KEYBOARD_OFF,
        KeyboardMode::Learning => id::KEYBOARD_LEARNING,
        KeyboardMode::Assistive => id::KEYBOARD_ASSISTIVE,
        KeyboardMode::Both => id::KEYBOARD_BOTH,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_line_does_something() {
        for mode in KeyboardMode::ALL {
            let message = pressed(&format!("{mode:?}"));
            assert!(matches!(message, Some(Message::Keyboard(KeyboardChange::Mode(m))) if m == mode));
        }
        for (place, _) in PLACES {
            let message = pressed(&format!("{place:?}"));
            assert!(matches!(message, Some(Message::Go(p)) if p == place));
        }
        assert!(matches!(pressed(SUGGEST), Some(Message::Keyboard(KeyboardChange::Suggest))));
        assert!(matches!(pressed(OPEN), Some(Message::ShowWindow)));
        assert!(matches!(pressed(QUIT), Some(Message::Quit)));
        assert!(pressed("other").is_none());
    }
}
