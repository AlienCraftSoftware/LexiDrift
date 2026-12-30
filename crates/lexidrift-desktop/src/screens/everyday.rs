//! Typing in other programs, beside the practice rounds: how much, how fast, and who fixed the mistakes.

use crate::app::{Everyday, Message};
use crate::ui::Ui;
use iced::widget::{column, row};
use iced::{Element, Fill};
use lexidrift_core::usage::Counts;
use lexidrift_i18n::id;

/// More would push the rounds off the page.
const WORDS: usize = 8;

pub fn view(ui: Ui, everyday: &Everyday) -> Element<'_, Message> {
    let words = ui.words;
    let kept =
        everyday.misspelled.iter().take(WORDS).map(|w| {
            words.fill(id::USAGE_WORD, &[("typed", &w.typed), ("word", &w.word), ("count", &w.count)])
        });
    let kept: Vec<String> = kept.collect();
    let kept = (!kept.is_empty())
        .then(|| column![ui.small(words.text(id::USAGE_WORDS)), ui.body(kept.join("   "))].spacing(4));
    let numbers = row![
        numbers(ui, words.text(id::USAGE_TODAY), &everyday.today),
        numbers(ui, words.text(id::USAGE_TOTAL), &everyday.total),
    ];
    let content = column![numbers.spacing(24), kept, ui.small(words.text(id::USAGE_ABOUT))];
    ui.section(words.text(id::USAGE_TITLE), vec![content.spacing(12).into()])
}

fn numbers<'a>(ui: Ui, name: &'a str, counts: &Counts) -> Element<'a, Message> {
    let words = ui.words;
    let number = |n: u64| words.number(n as f64, 0);
    let speed = counts.words_a_minute().zip(counts.characters_a_minute()).map(|(w, c)| {
        words.fill(id::USAGE_SPEED, &[("words", &words.number(w, 0)), ("characters", &words.number(c, 0))])
    });
    column![
        ui.ink(name, ui.tokens.accent),
        ui.body(words.fill(id::USAGE_TYPED, &[("words", &number(counts.words))])),
        speed.map(|speed| ui.body(speed)),
        ui.body(words.fill(id::USAGE_MISSPELLED, &[("count", &number(counts.misspelled))])),
        ui.body(words.fill(id::USAGE_BY_YOU, &[("count", &number(counts.fixed_by_you))])),
        ui.body(words.fill(id::USAGE_BY_KEYBOARD, &[("count", &number(counts.fixed_by_keyboard))])),
        ui.body(words.fill(id::USAGE_SUGGESTIONS, &[("count", &number(counts.suggestions_taken))])),
        ui.body(words.fill(id::USAGE_TAKEN_BACK, &[("count", &number(counts.taken_back))])),
    ]
    .spacing(4)
    .width(Fill)
    .into()
}
