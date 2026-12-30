//! Languages as NoteCraft shows them: a globe in the header, and a short code before each name.

use super::{SMALL, Ui, colour, filled};
use iced::widget::canvas::{self, Path, Stroke, path::arc::Elliptical};
use iced::widget::{Button, container};
use iced::{Color, Element, Point, Radians, Rectangle, Renderer, Theme, Vector, mouse};

struct Globe(Color);

impl<M> canvas::Program<M> for Globe {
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
        let globe = Path::new(|path| {
            path.circle(middle, 8.0);
            path.ellipse(Elliptical {
                center: middle,
                radii: Vector::new(3.6, 8.0),
                rotation: Radians(0.0),
                start_angle: Radians(0.0),
                end_angle: Radians(std::f32::consts::TAU),
            });
            for y in [-2.8, 2.8] {
                path.move_to(Point::new(middle.x - 7.4, middle.y + y));
                path.line_to(Point::new(middle.x + 7.4, middle.y + y));
            }
        });
        frame.stroke(&globe, Stroke::default().with_color(self.0).with_width(1.4));
        vec![frame.into_geometry()]
    }
}

/// `PT` for `pt-BR`.
fn short(code: &str) -> String {
    code.split('-').next().unwrap_or(code).to_uppercase()
}

impl Ui {
    /// The button in the header.
    pub fn language_button<'a, M: Clone + 'a>(self, code: &str, open: bool, message: M) -> Button<'a, M> {
        let globe = canvas::Canvas::new(Globe(colour(self.tokens.text))).width(20).height(20);
        self.option(short(code), open, message, Some(globe.into())).padding([5, 12])
    }

    pub fn language_choice<'a, M: Clone + 'a>(
        self,
        name: &'a str,
        code: &str,
        chosen: bool,
        message: M,
    ) -> Button<'a, M> {
        let fill = colour(self.tokens.text);
        // Swapped colours, so the code stands apart from the name in every theme.
        let badge: Element<'a, M> = container(self.text(short(code), SMALL, self.tokens.page))
            .center_x(38)
            .style(move |_| filled(fill).border(iced::border::rounded(4)))
            .into();
        self.option(name, chosen, message, Some(badge)).padding([5, 10])
    }
}
