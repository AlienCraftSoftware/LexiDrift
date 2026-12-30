//! The title of a page, with a clear way back in front of it.

use super::{Ui, buttons::Look, colour};
use iced::widget::canvas::{self, LineCap, LineJoin, Path, Stroke};
use iced::widget::{Row, button, row};
use iced::{Center, Color, Point, Rectangle, Renderer, Theme, mouse};

const SIDE: f32 = 48.0;

/// Drawn, not a letter, so it looks the same in every font.
struct Arrow(Color);

impl<M> canvas::Program<M> for Arrow {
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
        let arrow = Path::new(|path| {
            path.move_to(at(11.0, 0.0));
            path.line_to(at(-11.0, 0.0));
            path.move_to(at(-2.0, -9.0));
            path.line_to(at(-11.0, 0.0));
            path.line_to(at(-2.0, 9.0));
        });
        let stroke = Stroke::default().with_color(self.0).with_width(3.0);
        frame.stroke(&arrow, stroke.with_line_cap(LineCap::Round).with_line_join(LineJoin::Round));
        vec![frame.into_geometry()]
    }
}

impl Ui {
    pub fn title<'a, M: Clone + 'a>(self, title: &'a str, back: M) -> Row<'a, M> {
        let t = self.tokens;
        let look = Look { edge: t.accent, line: f32::from(t.edge * 2), ..self.quiet_look() };
        let arrow = canvas::Canvas::new(Arrow(colour(t.accent))).width(SIDE).height(SIDE);
        let back = button(arrow).padding(0).on_press(back).style(move |_, status| look.style(status));
        row![back, self.text(title, 32.0, t.text)].spacing(16).align_y(Center)
    }
}
