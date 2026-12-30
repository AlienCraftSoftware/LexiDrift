//! A gauge: a half circle that fills up, with its number, its name and a note. A star marks a new best.
//! It stands still, and says everything in words too.

use super::{SMALL, Ui, colour, filled};
use iced::widget::canvas::{self, Path, Stroke, path::Arc};
use iced::widget::{Canvas, column, container, row, stack};
use iced::{Center, Color, Element, Fill, Point, Radians, Rectangle, Renderer, Theme, border, mouse};
use lexidrift_core::theme::Rgb;
use std::f32::consts::{PI, TAU};

const WIDTH: f32 = 180.0;
const HEIGHT: f32 = 100.0;
const BAND: f32 = 16.0;
const STAR: f32 = 24.0;

pub struct Gauge<'a> {
    pub name: &'a str,
    pub value: String,
    /// From 0 to 1.
    pub full: f32,
    pub note: Option<String>,
    pub star: bool,
}

struct Dial {
    full: f32,
    line: f32,
    edge: Color,
    empty: Color,
    fill: Color,
}

impl<M> canvas::Program<M> for Dial {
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
        let center = Point::new(bounds.width / 2.0, bounds.height - self.line);
        let radius = center.x.min(center.y) - BAND / 2.0 - self.line;
        let mut arc = |from: f32, to: f32, width: f32, ink: Color| {
            let path = Path::new(|path| {
                path.arc(Arc { center, radius, start_angle: Radians(from), end_angle: Radians(to) });
            });
            frame.stroke(&path, Stroke::default().with_color(ink).with_width(width));
        };
        // The edge shows where the gauge ends, also where the empty part is nearly the colour of the card.
        let rim = self.line / radius;
        arc(PI - rim, TAU + rim, BAND + self.line * 2.0, self.edge);
        arc(PI, TAU, BAND, self.empty);
        if self.full > 0.0 {
            arc(PI, PI + PI * self.full.min(1.0), BAND, self.fill);
        }
        vec![frame.into_geometry()]
    }
}

struct Star(Color);

impl<M> canvas::Program<M> for Star {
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
        let star = Path::new(|path| {
            for corner in 0..10 {
                let far = if corner % 2 == 0 { 0.48 } else { 0.21 } * bounds.width;
                let angle = corner as f32 * PI / 5.0 - PI / 2.0;
                let point = Point::new(middle.x + far * angle.cos(), middle.y + far * angle.sin());
                if corner == 0 { path.move_to(point) } else { path.line_to(point) }
            }
            path.close();
        });
        frame.fill(&star, self.0);
        vec![frame.into_geometry()]
    }
}

impl Ui {
    pub fn star<'a, M: 'a>(self) -> Element<'a, M> {
        Canvas::new(Star(colour(self.tokens.accent))).width(STAR).height(STAR).into()
    }

    pub fn gauge<'a, M: 'a>(self, gauge: Gauge<'a>) -> Element<'a, M> {
        let t = self.tokens;
        let line = f32::from(t.edge);
        let dial = Dial {
            full: gauge.full,
            line,
            edge: colour(t.border),
            empty: colour(t.accent_soft),
            fill: colour(t.accent),
        };
        let value = container(self.text(gauge.value, 26.0, t.strong)).center_x(WIDTH).align_bottom(HEIGHT);
        let dial = stack![Canvas::new(dial).width(WIDTH).height(HEIGHT), value];
        let note = gauge.note.map(|note| self.text(note, SMALL, t.text));
        let star = gauge.star.then(|| self.star());
        let note = row![star, note].spacing(8).align_y(Center).height(STAR);
        self.card(column![dial, self.body(gauge.name), note].spacing(10).align_x(Center))
    }

    /// A quiet box for one thing, as wide as there is room.
    fn card<'a, M: 'a>(self, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
        let (fill, edge): (Rgb, Rgb) = (self.tokens.button, self.tokens.border);
        let line = f32::from(self.tokens.edge);
        container(content)
            .padding([16, 8])
            .center_x(Fill)
            .style(move |_| filled(colour(fill)).border(border::rounded(12).width(line).color(colour(edge))))
            .into()
    }
}
