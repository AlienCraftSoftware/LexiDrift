//! What each key press does.

use super::{App, Period, Screen, micros};
use iced::keyboard::{self, Key, Modifiers, key::Physical};
use lexidrift_core::trial::KeyInput;
use std::time::Instant;

impl App {
    pub(super) fn keyboard(&mut self, at: Instant, event: keyboard::Event) {
        let (key, modified, physical, modifiers, down, repeat) = match event {
            keyboard::Event::KeyPressed { key, modified_key, physical_key, modifiers, repeat, .. } => {
                (key, modified_key, physical_key, modifiers, true, repeat)
            }
            keyboard::Event::KeyReleased { key, modified_key, physical_key, modifiers, .. } => {
                (key, modified_key, physical_key, modifiers, false, false)
            }
            keyboard::Event::ModifiersChanged(_) => return,
        };
        self.watch_caps_lock(&modified, modifiers);
        let named = |name| down && !repeat && key == Key::Named(name);
        let (enter, escape) = (named(keyboard::key::Named::Enter), named(keyboard::key::Named::Escape));

        if escape && self.menu.take().is_some() {
            return;
        }
        let Screen::Typing(round) = &mut self.screen else {
            // These screens have a box to type in, so there only Escape means something.
            let has_box = matches!(self.screen, Screen::Keyboard(_) | Screen::Pad(_));
            let back = if let Screen::Report(report) = &self.screen { Some(report.back()) } else { None };
            if escape && matches!(self.screen, Screen::Pad(_)) {
                self.open_keyboard();
            } else if let Some(back) = back.filter(|_| escape) {
                self.show(back);
            } else if escape {
                self.screen = Screen::Home;
            } else if has_box {
            } else if enter {
                self.start_round();
            } else if down && !repeat && physical == Physical::Code(keyboard::key::Code::KeyM) {
                self.show_map(Period::AllTime);
            }
            return;
        };
        if escape {
            return self.finish_round();
        }
        if round.paused {
            if enter {
                round.paused = false;
                self.show_line();
            }
            return;
        }
        if enter {
            return self.finish_line(at);
        }
        if named(keyboard::key::Named::Tab) {
            if round.cue.is_spoken() {
                round.trial.replayed();
                self.say_line();
            }
            return;
        }
        if modifiers.command() || modifiers.alt() || modifiers.logo() {
            return; // A shortcut, not typing.
        }
        if let Physical::Code(code) = physical {
            let code = format!("{code:?}");
            let input = KeyInput {
                t: micros(round.shown, at),
                code: &code,
                down,
                shift: modifiers.shift(),
                caps: self.caps,
                repeat,
                touch: None,
            };
            let layout = self.layouts.iter().find(|l| l.id == self.settings.layout).expect("known layout");
            round.trial.key(layout, &input);
        }
    }

    /// Windows does not tell us about Caps Lock directly, but a capital without Shift gives it away.
    fn watch_caps_lock(&mut self, modified: &Key, modifiers: Modifiers) {
        if let Key::Character(text) = modified
            && let Some(c) = text.chars().next()
            && c.is_uppercase() != c.is_lowercase()
        {
            self.caps = c.is_uppercase() != modifiers.shift();
        }
    }
}
