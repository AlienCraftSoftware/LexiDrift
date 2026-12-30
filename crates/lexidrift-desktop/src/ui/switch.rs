//! An on/off switch with what it does beside it.

use super::{Ui, colour};
use iced::widget::{row, toggler};
use iced::{Center, Element, Fill};

impl Ui {
    /// On or off shows in the place of the knob and in the fill, never in colour alone.
    pub fn switch<'a, M: Clone + 'a>(self, about: &'a str, on: bool, message: M) -> Element<'a, M> {
        let t = self.tokens;
        let switch = toggler(on).size(30).on_toggle(move |_| message.clone()).style(move |_, _| {
            let (fill, knob) = if on { (t.accent, t.on_accent) } else { (t.button, t.text) };
            toggler::Style {
                background: colour(fill).into(),
                background_border_width: f32::from(t.edge),
                background_border_color: colour(if on { t.accent } else { t.text }),
                foreground: colour(knob).into(),
                foreground_border_width: 0.0,
                foreground_border_color: colour(knob),
                text_color: None,
                border_radius: None,
                padding_ratio: 0.16,
            }
        });
        row![switch, self.body(about).width(Fill)].spacing(16).align_y(Center).into()
    }
}
