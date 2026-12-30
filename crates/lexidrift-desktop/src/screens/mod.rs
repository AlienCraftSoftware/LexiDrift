//! The screens: large type, short lines, one obvious next step.

mod everyday;
mod header;
mod home;
mod keyboard;
mod map;
mod pad;
mod report;
mod results;
mod typing;

pub use map::{TRIES_FOR_COLOUR, keyboard as keyboard_picture};
pub use pad::report as pad_report;
pub use report::kind_name;
pub use results::gauges;

use crate::app::{App, Message, Period, Screen};
use crate::ui::Ui;
use iced::widget::{Button, column, container};
use iced::{Element, Fill};
use lexidrift_core::analyze::{Analysis, correct_keys_per_second};
use lexidrift_core::stats::Summary;
use lexidrift_i18n::{Text, Translator, id};

pub fn view(app: &App) -> Element<'_, Message> {
    let ui = app.ui();
    let screen = match &app.screen {
        Screen::Home => home::view(app),
        Screen::Typing(round) => typing::view(app, round),
        Screen::Results(screen) => results::view(app, screen),
        Screen::Report(screen) => report::view(app, screen),
        Screen::Reports(screen) => report::list(app, screen),
        Screen::Map(screen) => map::view(app, screen),
        Screen::Keyboard(screen) => keyboard::view(app, screen),
        Screen::Pad(screen) => pad::view(app, screen),
    };
    let notice = app.notice.as_ref().map(|n| ui.ink(n, ui.tokens.warn));
    let page = container(column![notice, screen].spacing(20).max_width(900)).center_x(Fill).padding(32);
    header::frame(app, page.into())
}

fn map_button<'a>(ui: Ui) -> Button<'a, Message> {
    ui.button(ui.words.text(id::COMMON_MAP_BUTTON), Message::Map(Period::AllTime)).padding([16, 24])
}

/// A moment in this computer's time.
pub fn when(ms: u64) -> String {
    i64::try_from(ms)
        .ok()
        .and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok())
        .map(|t| t.to_zoned(jiff::tz::TimeZone::system()).strftime("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

/// How fast the right letters came. Nothing before there is any typing.
fn correct_keys<'a>(ui: Ui, lines: impl Iterator<Item = &'a Analysis>) -> Option<Element<'a, Message>> {
    let rate = ui.words.number(correct_keys_per_second(lines)?, 1);
    Some(ui.body(ui.words.fill(id::COMMON_CORRECT_KEYS, &[("rate", &rate)])).into())
}

/// Median, average and spread of percentages.
pub fn accuracy_line(words: Translator, sentence: Text, s: &Summary, spread_decimals: usize) -> String {
    let spread = words.number(s.variance.sqrt(), spread_decimals);
    let (median, average) = (words.percent(s.median), words.percent(s.mean));
    words.fill(sentence, &[("median", &median), ("average", &average), ("spread", &spread)])
}

/// Median, average and spread of the time between keys.
pub fn gaps_line(words: Translator, s: &Summary) -> String {
    let [median, average, spread] = [s.median, s.mean, s.variance.sqrt()].map(|ms| words.number(ms, 0));
    words.fill(id::HOME_GAPS, &[("median", &median), ("average", &average), ("spread", &spread)])
}
