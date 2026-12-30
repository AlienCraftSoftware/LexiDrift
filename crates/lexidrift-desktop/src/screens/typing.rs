//! One line to type.

use crate::app::{App, Message, Round};
use iced::widget::{column, container, progress_bar, space};
use iced::{Element, Fill};
use lexidrift_i18n::id;

pub fn view<'a>(app: &'a App, round: &'a Round) -> Element<'a, Message> {
    let ui = app.ui();
    let t = ui.tokens;
    let (size, rtl) = (app.settings.text_size, app.layout().rtl);
    let line = &round.lines[round.index];
    let prompt = if round.paused {
        ui.reading_line(ui.words.text(id::TYPING_PAUSED).to_owned(), size, t.warn, rtl)
    } else if round.cue.is_shown() {
        ui.reading_line(line.shown.clone(), size, t.text, rtl)
    } else {
        container(ui.text(ui.words.text(id::TYPING_LISTEN), size, t.strong))
    };
    let hint = if round.paused {
        id::TYPING_HINT_PAUSED
    } else if round.cue.is_spoken() {
        id::TYPING_HINT_SPOKEN
    } else {
        id::TYPING_HINT_SHOWN
    };
    column![
        ui.body(
            ui.words.fill(id::TYPING_LINE, &[("line", &(round.index + 1)), ("lines", &round.lines.len())])
        ),
        progress_bar(0.0..=round.lines.len() as f32, round.index as f32).girth(12),
        space().height(24),
        container(prompt).padding(20).width(Fill),
        ui.input_box(ui.reading_line(format!("{}|", round.trial.typed()), size, t.strong, rtl)),
        space().height(24),
        ui.body(ui.words.text(hint)),
    ]
    .spacing(12)
    .into()
}
