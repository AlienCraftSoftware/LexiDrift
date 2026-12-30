//! Buttons: one main button, quiet ones, and choices of which one is picked.

use super::{BODY, Ui, colour, filled};
use iced::widget::text::IntoFragment;
use iced::widget::{Button, button, container, row, space};
use iced::{Center, Element, border};
use lexidrift_core::theme::{Rgb, Theme};

/// The colours of a button, resting and under the mouse.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub fill: Rgb,
    pub hover: Rgb,
    pub ink: Rgb,
    pub edge: Rgb,
    pub line: f32,
}

impl Look {
    pub fn style(self, status: button::Status) -> button::Style {
        let active = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(colour(if active { self.hover } else { self.fill }).into()),
            text_color: colour(self.ink),
            border: border::rounded(8).width(self.line).color(colour(self.edge)),
            ..button::Style::default()
        }
    }
}

impl Ui {
    fn strong_look(self) -> Look {
        let t = self.tokens;
        Look {
            fill: t.accent,
            hover: t.accent_hover,
            ink: t.on_accent,
            edge: t.accent,
            line: f32::from(t.edge),
        }
    }

    /// Softer than the main button, so that one stays the obvious next step.
    pub(super) fn chosen_look(self) -> Look {
        let t = self.tokens;
        Look {
            fill: t.accent_soft,
            hover: t.accent_soft,
            ink: t.text,
            edge: t.accent,
            line: f32::from(t.edge * 2),
        }
    }

    pub(super) fn quiet_look(self) -> Look {
        let t = self.tokens;
        Look { fill: t.button, hover: t.button_hover, ink: t.text, edge: t.border, line: f32::from(t.edge) }
    }

    /// The one obvious next step.
    pub fn main_button<'a, M: Clone + 'a>(self, name: &'a str, message: M) -> Button<'a, M> {
        let look = self.strong_look();
        button(self.text(name, 26.0, look.ink))
            .padding([16, 32])
            .style(move |_, status| look.style(status))
            .on_press(message)
    }

    pub fn button<'a, M: Clone + 'a>(self, name: &'a str, message: M) -> Button<'a, M> {
        self.choice(name, false, message)
    }

    /// A whole line of a list to press.
    pub fn line_button<'a, M: Clone + 'a>(
        self,
        content: impl Into<Element<'a, M>>,
        message: M,
    ) -> Button<'a, M> {
        let look = self.quiet_look();
        button(content).padding([10, 16]).style(move |_, status| look.style(status)).on_press(message)
    }

    /// One of several options. The chosen one is tinted, with a thick edge.
    pub fn choice<'a, M: Clone + 'a>(
        self,
        name: impl IntoFragment<'a>,
        chosen: bool,
        message: M,
    ) -> Button<'a, M> {
        self.option(name, chosen, message, None)
    }

    /// A theme to choose, with a dot in its own colours.
    pub fn theme_choice<'a, M: Clone + 'a>(
        self,
        name: &'a str,
        theme: Theme,
        chosen: bool,
        message: M,
    ) -> Button<'a, M> {
        let t = theme.tokens();
        let ring = border::rounded(10).width(6).color(colour(t.accent));
        let dot = container(space()).center(20).style(move |_| filled(colour(t.page)).border(ring));
        // On its own page colour, so the dot can be seen on any button.
        let patch =
            container(dot).padding(3).style(move |_| filled(colour(t.page)).border(border::rounded(13)));
        self.option(name, chosen, message, Some(patch.into()))
    }

    pub(super) fn option<'a, M: Clone + 'a>(
        self,
        name: impl IntoFragment<'a>,
        chosen: bool,
        message: M,
        picture: Option<Element<'a, M>>,
    ) -> Button<'a, M> {
        let look = if chosen { self.chosen_look() } else { self.quiet_look() };
        button(row![picture, self.text(name, BODY, look.ink)].spacing(8).align_y(Center))
            .padding([10, 16])
            .style(move |_, status| look.style(status))
            .on_press(message)
    }
}
