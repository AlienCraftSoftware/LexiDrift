//! The mistake map screen: a picture of the keyboard first, then the same facts in words.

mod fixes;
mod keyboard;

use super::{accuracy_line, gaps_line};
use crate::app::{App, MapScreen, Message, Period};
use crate::ui::Ui;
use iced::widget::{column, row, scrollable, space};
use iced::{Center, Element, Fill};
use lexidrift_core::map::{MistakeMap, SlowLetter, Verdict};
use lexidrift_i18n::id;
use std::fmt::Display;

const SHOWN: usize = 8;

pub fn view<'a>(app: &'a App, screen: &'a MapScreen) -> Element<'a, Message> {
    let (map, ui) = (&screen.map, app.ui());
    let words_in = |text| ui.words.text(text);
    let period = |name, value| ui.choice(words_in(name), screen.period == value, Message::Map(value));
    let header = row![
        ui.text(words_in(id::MAP_TITLE), 32.0, ui.tokens.text),
        space().width(Fill),
        period(id::MAP_ALL_TIME, Period::AllTime),
        period(id::MAP_LAST_SESSION, Period::LastSession),
        ui.button(words_in(id::COMMON_HOME), Message::Home),
    ]
    .spacing(8)
    .align_y(Center);
    let layout = app.layout();
    if map.lines == 0 {
        let empty = ui.words.fill(id::MAP_EMPTY, &[("keyboard", &layout.name)]);
        return column![header, ui.body(empty)].spacing(20).into();
    }
    let fixes = app.keyboards.iter().find(|k| k.layout == layout.id).map(|k| fixes::view(ui, k));
    let content = column![
        overall(ui, map),
        keyboard::view(ui, map, layout),
        ui.small(words_in(id::MAP_LEGEND)),
        fixes.map(|lines| ui.section(words_in(id::FIXES_TITLE), lines)),
        ui.section(words_in(id::MAP_WORDS), words(ui, map)),
        ui.section(words_in(id::MAP_LETTERS), letters(ui, map)),
        ui.section(words_in(id::MAP_DEPENDS), depends(ui, screen)),
        ui.section(words_in(id::MAP_SLOW), slow(ui, &map.slow_letters)),
        ui.section(words_in(id::MAP_SESSIONS), sessions(ui, map)),
        ui.small(words_in(id::MAP_NOT_MEDICAL)),
    ]
    .spacing(18);
    column![header, scrollable(content).height(Fill).width(Fill).spacing(8)].spacing(20).into()
}

fn overall(ui: Ui, map: &MistakeMap) -> Element<'_, Message> {
    let words = ui.words;
    let counts = words.fill(id::MAP_COUNTS, &[("lines", &map.lines), ("sessions", &map.sessions.len())]);
    let accuracy = map.accuracy.map(|a| ui.body(accuracy_line(words, id::MAP_RIGHT, &a, 1)));
    let gaps = map.interval_ms.map(|g| ui.body(gaps_line(words, &g)));
    column![ui.body(counts), accuracy, gaps].spacing(6).into()
}

/// `count` of `tries`, with a badge when it keeps happening.
fn counted<'a>(
    ui: Ui,
    what: String,
    count: usize,
    tries: usize,
    repeating: bool,
    clues: Option<String>,
) -> Element<'a, Message> {
    let times = if repeating { id::MAP_KEEPS_HAPPENING } else { id::MAP_SEEN_SO_FAR };
    let mut times = ui.words.fill(times, &[("count", &count), ("tries", &tries)]);
    if let Some(clues) = clues {
        times = ui.words.fill(id::MAP_WITH_CLUES, &[("times", &times), ("clues", &clues)]);
    }
    let ink = if repeating { ui.tokens.bad } else { ui.tokens.text };
    row![ui.ink(what, ink).width(360), ui.ink(times, ink)].spacing(12).into()
}

fn words(ui: Ui, map: &MistakeMap) -> Vec<Element<'_, Message>> {
    if map.words.is_empty() {
        return vec![ui.body(ui.words.text(id::MAP_NO_WORDS)).into()];
    }
    map.words
        .iter()
        .take(SHOWN)
        .map(|w| {
            let quoted = |word: &str| format!("\"{word}\"");
            let what = ui
                .words
                .fill(id::PATTERN_TYPED, &[("typed", &quoted(&w.typed)), ("expected", &quoted(&w.word))]);
            counted(ui, what, w.count, w.tries, w.repeating, None)
        })
        .collect()
}

fn letters(ui: Ui, map: &MistakeMap) -> Vec<Element<'_, Message>> {
    if map.patterns.is_empty() {
        return vec![ui.body(ui.words.text(id::MAP_NO_LETTERS)).into()];
    }
    map.patterns
        .iter()
        .take(SHOWN)
        .map(|p| counted(ui, ui.words.pattern(p), p.count, p.tries, p.repeating, ui.words.clues(&p.clues)))
        .collect()
}

fn depends(ui: Ui, screen: &MapScreen) -> Vec<Element<'_, Message>> {
    let mut lines: Vec<Element<Message>> = screen
        .map
        .comparisons
        .iter()
        .map(|c| {
            let ink = match c.verdict {
                Verdict::NotEnoughYet => ui.tokens.muted,
                Verdict::NoClearDifference => ui.tokens.text,
                Verdict::FirstIsHarder | Verdict::SecondIsHarder => ui.tokens.bad,
            };
            ui.ink(ui.words.comparison(c), ink).into()
        })
        .collect();
    for (right, pressed) in &screen.shared {
        let name = |code: &str| code.trim_start_matches("Key").to_owned();
        lines.push(
            ui.ink(
                ui.words.fill(id::MAP_SAME_PLACE, &[("pressed", &name(pressed)), ("right", &name(right))]),
                ui.tokens.bad,
            )
            .into(),
        );
    }
    lines
}

fn slow(ui: Ui, letters: &[SlowLetter]) -> Vec<Element<'_, Message>> {
    if letters.is_empty() {
        return vec![ui.body(ui.words.text(id::MAP_NO_SLOW)).into()];
    }
    letters
        .iter()
        .take(SHOWN)
        .map(|s| {
            ui.body(ui.words.fill(
                id::MAP_SLOW_LETTER,
                &[
                    ("letter", &s.letter),
                    ("time", &ui.words.number(s.median_ms, 0)),
                    ("times", &ui.words.number(s.times_usual, 1)),
                ],
            ))
            .into()
        })
        .collect()
}

fn sessions(ui: Ui, map: &MistakeMap) -> Vec<Element<'_, Message>> {
    map.sessions
        .iter()
        .rev()
        .take(SHOWN)
        .map(|s| {
            let when = i64::try_from(s.started_ms)
                .ok()
                .and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok())
                .map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_default();
            let lines = ui.words.count(id::COMMON_LINES, s.lines as f64);
            let right = ui.words.percent(s.accuracy);
            let gap = s.interval_ms.map(|g| ui.words.number(g.median, 0));
            let sentence = if gap.is_some() { id::MAP_SESSION_GAP } else { id::MAP_SESSION };
            let time = gap.unwrap_or_default();
            let values: [(&str, &dyn Display); 4] =
                [("when", &when), ("lines", &lines), ("right", &right), ("time", &time)];
            ui.body(ui.words.fill(sentence, &values)).into()
        })
        .collect()
}
