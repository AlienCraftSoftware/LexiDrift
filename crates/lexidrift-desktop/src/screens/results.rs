//! What happened in the round just finished.

use super::{correct_keys, map_button};
use crate::app::{App, Done, Message};
use iced::widget::{Column, column, row, scrollable};
use iced::{Center, Element, Fill};
use lexidrift_core::analyze::first_try_accuracy;
use lexidrift_i18n::id;

pub fn view<'a>(app: &'a App, lines: &'a [Done]) -> Element<'a, Message> {
    let ui = app.ui();
    let (t, words) = (ui.tokens, ui.words);
    let mistakes: Vec<_> = lines.iter().flat_map(|d| &d.analysis.mistakes).collect();
    let fixed = mistakes.iter().filter(|m| m.corrected).count();
    let right = first_try_accuracy(lines.iter().map(|d| &d.analysis)) * 100.0;
    let typed: usize = lines.iter().map(|d| d.analysis.typed_chars.saturating_sub(1)).sum();
    let minutes = lines.iter().map(|d| d.analysis.typing_ms).sum::<f64>() / 60_000.0;
    // Five characters count as one word, the usual typing measure.
    let speed = (minutes > 0.0).then(|| typed as f64 / 5.0 / minutes);

    let mut list = Column::new().spacing(10);
    for d in lines.iter().filter(|d| !d.analysis.mistakes.is_empty()) {
        for m in &d.analysis.mistakes {
            let what = words.mistake(m);
            list = list.push(if m.corrected {
                ui.ink(words.fill(id::RESULTS_FIXED_IT, &[("mistake", &what)]), t.good)
            } else {
                ui.ink(what, t.bad)
            });
        }
    }
    if mistakes.is_empty() {
        list = list.push(ui.ink(words.text(id::RESULTS_NO_MISTAKES), t.good));
    }
    let speed = speed.map(|s| ui.body(words.fill(id::RESULTS_SPEED, &[("speed", &words.number(s, 0))])));
    let summary = words.fill(id::RESULTS_MISTAKES, &[("mistakes", &mistakes.len()), ("fixed", &fixed)]);
    let total = app
        .done
        .iter()
        .map(|d| d.round)
        .fold((None, 0), |(last, n), r| (Some(r), if last == Some(r) { n } else { n + 1 }));
    column![
        ui.text(words.text(id::RESULTS_DONE), 40.0, t.good),
        ui.body(words.fill(id::RESULTS_TOTAL, &[("round", &total.1)])),
        ui.text(words.fill(id::RESULTS_RIGHT, &[("right", &words.percent(right))]), 30.0, t.text),
        ui.body(summary),
        correct_keys(ui, lines.iter().map(|d| &d.analysis)),
        speed,
        row![
            ui.main_button(words.text(id::RESULTS_NEXT), Message::Start),
            map_button(ui),
            ui.button(words.text(id::COMMON_HOME), Message::Home).padding([16, 24]),
            ui.body(words.text(id::RESULTS_KEYS)),
        ]
        .spacing(16)
        .align_y(Center),
        scrollable(list).height(Fill).width(Fill),
    ]
    .spacing(16)
    .into()
}
