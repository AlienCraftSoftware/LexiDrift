//! From LexiDrift's colours to iced's.

use super::Ui;
use iced::theme::{self, Palette};
use iced::{Color, Theme};
use lexidrift_core::theme::{Mode, Rgb};

pub fn colour(Rgb(r, g, b): Rgb) -> Color {
    Color::from_rgb8(r, g, b)
}

/// A computer that does not say counts as light.
pub fn mode_of(mode: theme::Mode) -> Mode {
    if mode == theme::Mode::Dark { Mode::Dark } else { Mode::Light }
}

impl Ui {
    /// For the parts iced colours itself: the window, scroll bars and the progress bar.
    pub fn window_theme(self) -> Theme {
        let t = self.tokens;
        let palette = Palette {
            background: colour(t.page),
            text: colour(t.text),
            primary: colour(t.accent),
            success: colour(t.good),
            warning: colour(t.warn),
            danger: colour(t.bad),
        };
        Theme::custom("LexiDrift", palette)
    }
}
