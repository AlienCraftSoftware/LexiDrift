//! The gear that opens the options.

use super::{Ui, colour};
use iced::widget::canvas::{self, LineJoin, Path, Stroke};
use iced::widget::{Button, button};
use iced::{Color, Point, Rectangle, Renderer, Theme, mouse};
use std::f32::consts::TAU;

const TEETH: usize = 8;
const SIDE: f32 = 34.0;

struct Gear(Color);

impl<M> canvas::Program<M> for Gear {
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
        let gear = Path::new(|path| {
            for tooth in 0..TEETH {
                // Up the side of a tooth, over it, and down again. Turns are parts of one tooth.
                for (turn, far) in [(0.0, 6.6), (0.12, 9.2), (0.42, 9.2), (0.54, 6.6)] {
                    let angle = (tooth as f32 + turn) / TEETH as f32 * TAU;
                    let point = Point::new(middle.x + far * angle.cos(), middle.y + far * angle.sin());
                    if tooth == 0 && turn == 0.0 { path.move_to(point) } else { path.line_to(point) }
                }
            }
            path.close();
            path.circle(middle, 2.8);
        });
        let stroke = Stroke::default().with_color(self.0).with_width(1.6);
        frame.stroke(&gear, stroke.with_line_join(LineJoin::Round));
        vec![frame.into_geometry()]
    }
}

impl Ui {
    /// `open` when the options are on the screen.
    pub fn gear_button<'a, M: Clone + 'a>(self, open: bool, message: M) -> Button<'a, M> {
        let look = if open { self.chosen_look() } else { self.quiet_look() };
        let gear = canvas::Canvas::new(Gear(colour(look.ink))).width(SIDE).height(SIDE);
        button(gear).padding(0).on_press(message).style(move |_, status| look.style(status))
    }
}
