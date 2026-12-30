//! What the corrector would do now, in words.

use super::SHOWN;
use crate::app::Message;
use crate::ui::Ui;
use iced::Element;
use lexidrift_core::profile::{KeyboardProfile, Why};
use lexidrift_i18n::id;
use std::fmt::Display;

pub fn view<'a>(ui: Ui, profile: &KeyboardProfile) -> Vec<Element<'a, Message>> {
    let words = ui.words;
    let quoted = |word: &str| format!("\"{word}\"");
    let mut lines = Vec::new();
    for fix in profile.words.iter().take(SHOWN) {
        let values: [(&str, &dyn Display); 2] =
            [("typed", &quoted(&fix.typed)), ("word", &quoted(&fix.word))];
        lines.push(ui.ink(words.fill(id::FIXES_WORD, &values), ui.tokens.good));
    }
    for habit in profile.letters.iter().take(SHOWN) {
        let mistake = words.letters(habit.kind, &habit.typed, &habit.expected);
        lines.push(ui.ink(words.fill(id::FIXES_LETTERS, &[("mistake", &mistake)]), ui.tokens.good));
    }
    if lines.is_empty() {
        lines.push(ui.body(words.text(id::FIXES_NONE)));
    }
    let waiting = |why| profile.waiting.iter().filter(move |w| w.why == why);
    for w in waiting(Why::RealWord).take(3) {
        let values: [(&str, &dyn Display); 2] = [("typed", &quoted(&w.typed)), ("word", &quoted(&w.word))];
        lines.push(ui.body(words.fill(id::FIXES_REAL_WORD, &values)));
    }
    if waiting(Why::NoDictionary).next().is_some() {
        lines.push(ui.ink(words.text(id::FIXES_NO_LIST), ui.tokens.warn));
    }
    let learning = waiting(Why::SeenTooLittle).chain(waiting(Why::SeveralWords)).count();
    if learning > 0 {
        lines.push(ui.body(words.fill(id::FIXES_LEARNING, &[("count", &learning)])));
    }
    if let Some(test) = profile.test {
        let mistakes: [(&str, &dyn Display); 2] = [("fixed", &test.fixed), ("mistakes", &test.mistakes)];
        lines.push(ui.body(words.fill(id::FIXES_TEST, &mistakes)));
        let spoiled = test.spoiled + test.fixed_wrongly;
        let ink = if spoiled == 0 { ui.tokens.text } else { ui.tokens.bad };
        lines.push(ui.ink(words.fill(id::FIXES_SPOILED, &[("count", &spoiled)]), ink));
    }
    lines.into_iter().map(Element::from).collect()
}
