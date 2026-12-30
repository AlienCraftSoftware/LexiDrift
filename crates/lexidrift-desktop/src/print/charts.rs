//! The charts, as drawings inside the page. One measure in each, and every chart says its numbers.

use super::{css, safe};
use crate::screens::keyboard_picture::{bend, heat, rows, slips};
use lexidrift_core::layout::{Layout, key_position};
use lexidrift_core::map::MistakeMap;
use lexidrift_core::theme::Tokens;
use std::f64::consts::PI;
use std::fmt::Write;

pub struct Bar {
    pub name: String,
    pub count: usize,
    pub note: String,
}

pub struct Dot {
    pub value: f64,
    /// A new best then.
    pub best: bool,
}

/// The same half circle as on the screen.
pub fn gauge(t: Tokens, full: f32, value: &str) -> String {
    let arc = |part: f64, width: f64, ink: String| {
        let angle = PI * (1.0 - part);
        let (x, y) = (90.0 + 72.0 * angle.cos(), 90.0 - 72.0 * angle.sin());
        format!(
            "<path d=\"M18 90A72 72 0 0 1 {x:.2} {y:.2}\" fill=none stroke=\"{ink}\" stroke-width={width} />"
        )
    };
    let full = f64::from(full.clamp(0.0, 1.0));
    let fill = if full > 0.0 { arc(full, 16.0, css(t.accent)) } else { String::new() };
    format!(
        "<svg viewBox=\"0 0 180 96\">{}{}{fill}\
         <text x=90 y=88 text-anchor=middle font-size=25 fill=\"{}\">{}</text></svg>",
        arc(1.0, 18.0, css(t.border)),
        arc(1.0, 16.0, css(t.accent_soft)),
        css(t.text),
        safe(value),
    )
}

pub fn star(t: Tokens) -> String {
    format!("<svg class=star viewBox=\"-10 -10 20 20\">{}</svg>", star_at(t, 0.0, 0.0, 9.5))
}

fn star_at(t: Tokens, x: f64, y: f64, size: f64) -> String {
    let points: String = (0..10)
        .map(|corner| {
            let far = if corner % 2 == 0 { size } else { size * 0.44 };
            let angle = f64::from(corner) * PI / 5.0 - PI / 2.0;
            format!("{:.2},{:.2} ", x + far * angle.cos(), y + far * angle.sin())
        })
        .collect();
    format!("<polygon points=\"{points}\" fill=\"{}\" />", css(t.accent))
}

/// A line through all rounds, oldest first. `most` is the end of the scale, when it has one.
///
/// The scale does not start at zero, because small steps matter here. Its two ends are written beside it.
pub fn over_time(
    t: Tokens,
    dots: &[Dot],
    most: Option<f64>,
    (first, last): &(String, String),
    number: &dyn Fn(f64) -> String,
) -> String {
    const LEFT: f64 = 42.0;
    const RIGHT: f64 = 260.0;
    const TOP: f64 = 16.0;
    const BOTTOM: f64 = 92.0;
    let values = || dots.iter().map(|d| d.value);
    let low = ((values().fold(f64::MAX, f64::min) - 1.0) / 10.0).floor().max(0.0) * 10.0;
    let high = most.unwrap_or_else(|| ((values().fold(0.0, f64::max) + 1.0) / 10.0).ceil() * 10.0);
    let x = |i: usize| LEFT + 8.0 + (RIGHT - LEFT - 16.0) * i as f64 / (dots.len().max(2) - 1) as f64;
    let y = |value: f64| BOTTOM - (BOTTOM - TOP) * (value - low) / (high - low).max(1.0);
    let (ink, line, accent) = (css(t.text), css(t.border), css(t.accent));

    let mut svg = String::from("<svg viewBox=\"0 0 300 112\" font-size=10>");
    for value in [low, high] {
        let at = y(value);
        let _ = write!(
            svg,
            "<path d=\"M{LEFT} {at:.1}H{RIGHT}\" stroke=\"{line}\" stroke-width=.75 />\
             <text x={} y={:.1} text-anchor=end fill=\"{ink}\">{}</text>",
            LEFT - 5.0,
            at + 3.5,
            safe(&number(value)),
        );
    }
    let path: String =
        dots.iter().enumerate().map(|(i, d)| format!("{:.1},{:.1} ", x(i), y(d.value))).collect();
    let _ = write!(svg, "<polyline points=\"{path}\" fill=none stroke=\"{accent}\" stroke-width=1.5 />");
    // Many rounds stand close together, so their dots get smaller.
    let size = if dots.len() > 30 { 1.5 } else { 2.5 };
    for (i, dot) in dots.iter().enumerate() {
        let (x, y) = (x(i), y(dot.value));
        if dot.best {
            svg += &star_at(t, x, y, 6.0);
        } else {
            let _ = write!(svg, "<circle cx={x:.1} cy={y:.1} r={size} fill=\"{accent}\" />");
        }
    }
    if let Some(dot) = dots.last() {
        let (at, value) = (y(dot.value) + 3.5, safe(&number(dot.value)));
        let _ =
            write!(svg, "<text x={} y={at:.1} font-weight=bold fill=\"{ink}\">{value}</text>", RIGHT + 1.0);
    }
    let _ = write!(
        svg,
        "<text x={LEFT} y=108 fill=\"{ink}\">{first}</text>\
         <text x={RIGHT} y=108 text-anchor=end fill=\"{ink}\">{last}</text></svg>"
    );
    svg
}

/// Longest first, all from the same start.
pub fn bars(bars: &[Bar]) -> String {
    let most = bars.iter().map(|b| b.count).max().unwrap_or(1).max(1);
    let bar = |b: &Bar| {
        let width = 100.0 * b.count as f64 / most as f64;
        format!(
            "<div class=bar>{}<div style=\"width:{width:.1}%\"></div>{}</div>",
            safe(&b.name),
            safe(&b.note)
        )
    };
    bars.iter().map(bar).collect()
}

/// The keyboard of the mistake map.
pub fn keyboard(t: Tokens, map: &MistakeMap, layout: &Layout, tries: usize) -> String {
    const KEY: f32 = 40.0;
    const GAP: f32 = 3.0;
    let side = KEY - GAP;
    let mut svg =
        format!("<svg class=keyboard viewBox=\"-1 -1 {} {}\" font-size=16>", KEY * 14.75, KEY * 4.0);
    for (y, keys) in rows(layout).into_iter().enumerate() {
        for (x, code, letter) in keys {
            let (x, y) = (x * KEY, y as f32 * KEY);
            let fill = css(heat(&t, map.keys.iter().find(|k| k.code == code), tries));
            let _ = write!(
                svg,
                "<rect x={x} y={y} width={side} height={side} rx=5 fill=\"{fill}\" stroke=\"{}\" stroke-width=.75 />\
                 <text x={} y={} text-anchor=middle fill=\"{}\">{}</text>",
                css(t.border),
                x + side / 2.0,
                y + side / 2.0 + 5.5,
                css(t.text),
                safe(letter),
            );
        }
    }
    let slips = slips(map, layout);
    let most = slips.iter().map(|s| s.2).max().unwrap_or(1).max(10) as f32;
    let centre = |code| key_position(code).map(|(x, y)| (x * KEY + side / 2.0, y * KEY + side / 2.0));
    for (from, to, count) in slips {
        let (Some(a), Some(b)) = (centre(from), centre(to)) else { continue };
        let (middle, width) = (bend(a, b), 1.0 + 3.0 * count as f32 / most);
        let _ = write!(
            svg,
            "<g opacity=.75><path d=\"M{} {}Q{} {} {} {}\" fill=none stroke=\"{ink}\" stroke-width={width} />\
             <circle cx={} cy={} r={} fill=\"{ink}\" /></g>",
            a.0,
            a.1,
            middle.0,
            middle.1,
            b.0,
            b.1,
            b.0,
            b.1,
            width + 1.5,
            ink = css(t.bad),
        );
    }
    svg + "</svg>"
}
