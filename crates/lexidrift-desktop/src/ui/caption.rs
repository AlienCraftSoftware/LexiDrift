//! Minimize, maximize and close, drawn as Windows draws them.

use super::{Ui, colour, filled};
use iced::widget::canvas::{self, Path, Stroke};
use iced::widget::{Button, button};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, mouse};
use lexidrift_core::theme::Rgb;

pub const HEADER_HEIGHT: f32 = 44.0;
/// The red Windows uses behind a close button.
const CLOSE: Rgb = Rgb::hex(0xc42b1c);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caption {
    Minimize,
    Maximize,
    Restore,
    Close,
}

struct Sign {
    kind: Caption,
    ink: Color,
}

impl<M> canvas::Program<M> for Sign {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let middle = frame.center();
        let at = |x: f32, y: f32| Point::new(middle.x + x, middle.y + y);
        let line = |from, to| Path::line(from, to);
        let shapes = match self.kind {
            Caption::Minimize => vec![line(at(-5.0, 0.5), at(5.0, 0.5))],
            Caption::Maximize => vec![Path::rectangle(at(-4.5, -4.5), Size::new(9.0, 9.0))],
            Caption::Restore => vec![
                Path::rectangle(at(-4.5, -2.5), Size::new(7.0, 7.0)),
                line(at(-2.5, -4.5), at(4.5, -4.5)),
                line(at(4.5, -4.5), at(4.5, 2.5)),
            ],
            Caption::Close => vec![line(at(-5.0, -5.0), at(5.0, 5.0)), line(at(-5.0, 5.0), at(5.0, -5.0))],
        };
        for shape in shapes {
            frame.stroke(&shape, Stroke::default().with_color(self.ink).with_width(1.2));
        }
        vec![frame.into_geometry()]
    }
}

impl Ui {
    pub fn caption_button<'a, M: Clone + 'a>(self, kind: Caption, message: M) -> Button<'a, M> {
        let sign = canvas::Canvas::new(Sign { kind, ink: colour(self.tokens.text) });
        let hover = colour(if kind == Caption::Close { CLOSE } else { self.tokens.button_hover });
        button(sign.width(46).height(HEADER_HEIGHT)).padding(0).on_press(message).style(move |_, status| {
            let active = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let background = if active { filled(hover).background } else { None };
            button::Style { background, ..button::Style::default() }
        })
    }
}
