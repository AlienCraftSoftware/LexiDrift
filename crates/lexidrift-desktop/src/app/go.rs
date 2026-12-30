//! Going straight to a screen from outside the window, such as from the icon by the clock.

use super::{App, Message, Period, Screen};
use iced::Task;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// A new round.
    Practice,
    Pad,
    Map,
    Options,
}

impl App {
    /// Shows the window with this screen. A round on its way is kept: finished, or gone on with.
    pub(super) fn go(&mut self, place: Place) -> Task<Message> {
        self.menu = None;
        if matches!(self.screen, Screen::Typing(_)) {
            if place == Place::Practice {
                return Self::show_window();
            }
            self.finish_round();
        }
        let open = self.update(match place {
            Place::Practice => Message::Start,
            Place::Pad => Message::OpenPad,
            Place::Map => Message::Map(Period::AllTime),
            Place::Options => Message::OpenKeyboard,
        });
        Task::batch([Self::show_window(), open])
    }

    /// Ends the app, also when closing only hides it.
    pub(super) fn quit(&mut self) -> Task<Message> {
        if matches!(self.screen, Screen::Typing(_)) {
            self.finish_round();
        }
        iced::exit()
    }
}
