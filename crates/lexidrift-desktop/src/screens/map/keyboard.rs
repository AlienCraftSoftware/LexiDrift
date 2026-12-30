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
/// A key is coloured once it was asked for this often. Fewer tries say too little.
const TRIES_FOR_COLOUR: usize = 5;
/// The mistake rate that gets the strongest colour.
const STRONGEST: f32 = 0.3;

fn heat(tokens: &Tokens, stat: Option<&KeyStat>) -> Rgb {
    let Some(stat) = stat.filter(|s| s.tries >= TRIES_FOR_COLOUR) else { return tokens.button };
    let strength = (stat.mistakes as f32 / stat.tries as f32 / STRONGEST).min(1.0);
    tokens.button.mix(tokens.hot_key, strength)
}

pub fn view<'a>(ui: Ui, map: &'a MistakeMap, layout: &'a Layout) -> Element<'a, Message> {
    let mut rows: [Vec<(f32, &str, &str)>; 4] = Default::default();
    for (code, letter) in layout.keys() {
        if let Some((x, y)) = key_position(code)
            && let Some(row) = rows.get_mut(y as usize)
        {
            row.push((x, code, letter));
        }
    }
    // Colour alone sets the keys apart, unless the theme wants thick edges.
    let edge = match ui.tokens.edge {
        0 | 1 => border::rounded(6),
        line => border::rounded(6).width(f32::from(line)).color(colour(ui.tokens.border)),
    };
    let rows = rows.into_iter().map(|mut keys| {
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        let indent = keys.first().map_or(0.0, |k| k.0 * KEY);
        let keys = keys.into_iter().map(|(_, code, letter)| {
            let fill = heat(&ui.tokens, map.keys.iter().find(|k| k.code == code));
            container(ui.text(letter, 22.0, ui.tokens.text))
                .center(KEY - GAP)
                .style(move |_| filled(colour(fill)).border(edge))
                .into()
        });
        row![space().width(indent), row(keys).spacing(GAP)].into()
    });
    // Only slips that keep happening. One-off slips would hide them.
    let key = |text: &str| Some(layout.key_for(text.chars().next()?)?.0);
    let slips = Slips {
        ink: Color { a: 0.75, ..colour(ui.tokens.bad) },
        keys: map
            .patterns
            .iter()
            .filter(|p| p.repeating && p.kind == MistakeKind::Wrong)
            .filter_map(|p| Some((key(&p.expected)?, key(&p.typed)?, p.count)))
            .collect(),
    };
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
            // Bent to one side, so b for d and d for b stay two lines.
            let bend =
                Point::new((a.x + b.x) / 2.0 + (b.y - a.y) * 0.2, (a.y + b.y) / 2.0 - (b.x - a.x) * 0.2);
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
