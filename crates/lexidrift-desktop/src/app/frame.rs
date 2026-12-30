//! The window's own frame: Windows draws none, so moving, resizing and closing are asked for here.

use super::{App, Message, Screen};
use iced::window::{self, Direction};
use iced::{Subscription, Task};

/// What a press on the header or on the window's edge asks for.
#[derive(Debug, Clone, Copy)]
pub enum Frame {
    Move,
    Resize(Direction),
    Minimize,
    /// Fill the screen, or go back.
    Maximize,
    Close,
    /// The size changed, perhaps by snapping, so ask whether the window fills the screen.
    Resized,
    Filled(bool),
}

/// A list that opens below the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Language,
    Theme,
}

impl App {
    pub(super) fn frame(&mut self, frame: Frame) -> Task<Message> {
        let window = window::latest();
        match frame {
            Frame::Filled(filled) => {
                self.fills_screen = filled;
                return Task::none();
            }
            Frame::Resized => {
                return window
                    .and_then(window::is_maximized)
                    .map(|filled| Message::Frame(Frame::Filled(filled)));
            }
            _ => self.menu = None,
        }
        match frame {
            Frame::Move => window.and_then(window::drag),
            Frame::Resize(side) => window.and_then(move |id| window::drag_resize(id, side)),
            Frame::Minimize => window.and_then(|id| window::minimize(id, true)),
            Frame::Maximize => window.and_then(window::toggle_maximize),
            Frame::Close => window.and_then(window::close),
            Frame::Resized | Frame::Filled(_) => Task::none(),
        }
    }

    /// Opens a menu, or closes it when it is open already.
    pub(super) fn toggle_menu(&mut self, menu: Menu) {
        self.menu = (self.menu != Some(menu)).then_some(menu);
        // Time spent in a menu is not typing time.
        if let Screen::Typing(round) = &mut self.screen {
            round.paused = true;
            self.speech.stop();
        }
    }

    pub(super) fn frame_events() -> Subscription<Message> {
        window::resize_events().map(|_| Message::Frame(Frame::Resized))
    }
}
