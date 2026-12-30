//! The keyboard, coloured by mistakes, with a line for each slip that keeps happening.

use crate::app::Message;
use crate::ui::{Ui, colour, filled};
use iced::widget::{Canvas, canvas, column, container, row, space, stack};
use iced::{Color, Element, Fill, Point, Rectangle, Renderer, Theme, border, mouse};
use lexidrift_core::analyze::MistakeKind;
use lexidrift_core::layout::{Layout, key_position};
use lexidrift_core::map::{KeyStat, MistakeMap};
use lexidrift_core::theme::{Rgb, Tokens};

const KEY: f32 = 58.0;
const GAP: f32 = 4.0;
/// The mistake rate that gets the strongest colour.
const STRONGEST: f32 = 0.3;

pub fn heat(tokens: &Tokens, stat: Option<&KeyStat>, tries: usize) -> Rgb {
    let Some(stat) = stat.filter(|s| s.tries >= tries) else { return tokens.button };
    let strength = (stat.mistakes as f32 / stat.tries as f32 / STRONGEST).min(1.0);
    tokens.button.mix(tokens.hot_key, strength)
}

/// The keys of each row, from the left: how far along, the key, and its letter.
pub fn rows(layout: &Layout) -> [Vec<(f32, &str, &str)>; 4] {
    let mut rows: [Vec<_>; 4] = Default::default();
    for (code, letter) in layout.keys() {
        if let Some((x, y)) = key_position(code)
            && let Some(row) = rows.get_mut(y as usize)
        {
            row.push((x, code, letter));
        }
    }
    rows.iter_mut().for_each(|keys| keys.sort_by(|a, b| a.0.total_cmp(&b.0)));
    rows
}

/// The key that was meant, the key that was pressed, and how often. Only slips that keep happening: one-off
/// slips would hide them.
pub fn slips<'a>(map: &MistakeMap, layout: &'a Layout) -> Vec<(&'a str, &'a str, usize)> {
    let key = |text: &str| Some(layout.key_for(text.chars().next()?)?.0);
    let repeating = map.patterns.iter().filter(|p| p.repeating && p.kind == MistakeKind::Wrong);
    repeating.filter_map(|p| Some((key(&p.expected)?, key(&p.typed)?, p.count))).collect()
}

/// The point that bends the line between two keys to one side, so b for d and d for b stay two lines.
pub fn bend(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    ((a.0 + b.0) / 2.0 + (b.1 - a.1) * 0.2, (a.1 + b.1) / 2.0 - (b.0 - a.0) * 0.2)
}

/// A key is coloured once it was asked for `tries` times.
pub fn view<'a>(ui: Ui, map: &'a MistakeMap, layout: &'a Layout, tries: usize) -> Element<'a, Message> {
    // Colour alone sets the keys apart, unless the theme wants thick edges.
    let edge = match ui.tokens.edge {
        0 | 1 => border::rounded(6),
        line => border::rounded(6).width(f32::from(line)).color(colour(ui.tokens.border)),
    };
    let rows = rows(layout).into_iter().map(|keys| {
        let indent = keys.first().map_or(0.0, |k| k.0 * KEY);
        let keys = keys.into_iter().map(|(_, code, letter)| {
            let fill = heat(&ui.tokens, map.keys.iter().find(|k| k.code == code), tries);
            container(ui.text(letter, 22.0, ui.tokens.text))
                .center(KEY - GAP)
                .style(move |_| filled(colour(fill)).border(edge))
                .into()
        });
        row![space().width(indent), row(keys).spacing(GAP)].into()
    });
    let slips = Slips { ink: Color { a: 0.75, ..colour(ui.tokens.bad) }, keys: slips(map, layout) };
    let (width, height) = (KEY * 14.75, KEY * 4.0);
    let lines = Canvas::new(slips).width(width).height(height);
    container(stack![column(rows).spacing(GAP), lines].width(width).height(height)).center_x(Fill).into()
}

/// Lines from the key that was meant to the key that was pressed: thicker for more often.
struct Slips<'a> {
    keys: Vec<(&'a str, &'a str, usize)>,
    ink: Color,
}

impl canvas::Program<Message> for Slips<'_> {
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
        let centre = |code: &str| {
            let (x, y) = key_position(code)?;
            let half = (KEY - GAP) / 2.0;
            Some(Point::new(x * KEY + half, y * KEY + half))
        };
        let most = self.keys.iter().map(|s| s.2).max().unwrap_or(1).max(10) as f32;
        for (from, to, count) in &self.keys {
            let (Some(a), Some(b)) = (centre(from), centre(to)) else { continue };
            let bend = Point::from(bend((a.x, a.y), (b.x, b.y)));
            let curve = canvas::Path::new(|path| {
                path.move_to(a);
                path.quadratic_curve_to(bend, b);
            });
            let width = 1.5 + 4.5 * *count as f32 / most;
            frame.stroke(&curve, canvas::Stroke::default().with_width(width).with_color(self.ink));
            frame.fill(&canvas::Path::circle(b, width + 2.0), self.ink);
        }
        vec![frame.into_geometry()]
    }
}
