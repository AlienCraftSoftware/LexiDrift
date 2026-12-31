//! The start screen: begin a round, see progress, change settings.

use super::{accuracy_line, correct_keys, gaps_line, map_button};
use crate::app::{App, Done, Message, PAGE, Setting, Show};
use iced::widget::{column, row, scrollable};
use iced::{Center, Element};
use lexidrift_core::record::{Cue, Source};
use lexidrift_core::stats::summarize;
use lexidrift_i18n::{Text, id};

pub fn view(app: &App) -> Element<'_, Message> {
    let ui = app.ui();
    let start = row![
        ui.main_button(ui.words.text(id::HOME_START), Message::Start),
        ui.body(ui.words.text(id::HOME_OR_ENTER)),
        map_button(ui),
        ui.button(ui.words.text(id::REPORT_ALL), Message::Show(Show::All(PAGE))).padding([16, 24]),
    ];
    let keyboard = crate::HAS_KEYBOARD
        .then(|| ui.button(ui.words.text(id::HOME_SYSTEM_KEYBOARD), Message::OpenKeyboard));
    let about = app.store.as_ref().map(|s| {
        let folder = ui.small(ui.words.fill(id::HOME_SAVED_HERE, &[("folder", &s.dir().display())]));
        column![folder, ui.small(crate::BUILD)].spacing(4)
    });
    scrollable(
        column![start.spacing(16).align_y(Center).wrap(), progress(app), practice(app), keyboard, about]
            .spacing(20),
    )
    .spacing(8)
    .into()
}

/// A row of settings to choose from: name, whether it is chosen, and what it sets.
fn setting<'a>(app: &App, title: Text, options: Vec<(&'a str, bool, Setting)>) -> Element<'a, Message> {
    let ui = app.ui();
    let button = |(name, chosen, set)| ui.choice(name, chosen, Message::Set(set)).into();
    ui.choices(ui.words.text(title), options.into_iter().map(button).collect())
}

/// What to type and how it is given.
fn practice(app: &App) -> Element<'_, Message> {
    let (s, ui) = (&app.settings, app.ui());
    let keyboards = app.layouts.iter();
    let keyboards = keyboards.map(|l| (l.name.as_str(), l.id == s.layout, Setting::Layout(l.id.clone())));
    let source = |name, value| (ui.words.text(name), s.source == value, Setting::Source(value));
    let cue = |name, value| (ui.words.text(name), s.cue == value, Setting::Cue(value));
    let speed = |name, value| (ui.words.text(name), s.voice_speed == value, Setting::VoiceSpeed(value));
    let size = |name, value| (ui.words.text(name), s.text_size == value, Setting::TextSize(value));
    let paste = (s.source == Some(Source::Book))
        .then(|| ui.button(ui.words.text(id::HOME_PASTE), Message::PasteBook));
    let sources = vec![
        source(id::SOURCE_MIX, None),
        source(id::SOURCE_PARAGRAPH, Some(Source::Paragraph)),
        source(id::SOURCE_WORDS, Some(Source::Words)),
        source(id::SOURCE_LETTERS, Some(Source::Letters)),
        source(id::SOURCE_BOOK, Some(Source::Book)),
    ];
    let cues = vec![
        cue(id::SOURCE_MIX, None),
        cue(id::CUE_SEE, Some(Cue::See)),
        cue(id::CUE_HEAR, Some(Cue::Hear)),
        cue(id::CUE_BOTH, Some(Cue::Both)),
    ];
    column![
        setting(app, id::HOME_KEYBOARD, keyboards.collect()),
        setting(app, id::HOME_TEXT, sources),
        paste,
        setting(app, id::HOME_HOW, cues),
        setting(
            app,
            id::HOME_VOICE,
            vec![speed(id::SPEED_SLOW, 0.7), speed(id::SPEED_NORMAL, 1.0), speed(id::SPEED_FAST, 1.3)]
        ),
        setting(
            app,
            id::HOME_LETTERS,
            vec![size(id::SIZE_MEDIUM, 28.0), size(id::SIZE_LARGE, 36.0), size(id::SIZE_HUGE, 48.0)]
        ),
    ]
    .spacing(20)
    .into()
}

/// Everything so far on this keyboard: median, average and spread.
fn progress(app: &App) -> Element<'_, Message> {
    let ui = app.ui();
    let words = ui.words;
    let lines: Vec<&Done> = app.done.iter().filter(|d| d.trial.layout == app.settings.layout).collect();
    let accuracy: Vec<f64> = lines.iter().map(|d| d.analysis.first_try_accuracy() * 100.0).collect();
    let gaps: Vec<f64> = lines.iter().flat_map(|d| d.analysis.intervals_ms()).collect();
    let (Some(accuracy), Some(gaps)) = (summarize(&accuracy), summarize(&gaps)) else {
        return ui.body(words.text(id::HOME_NO_ROUNDS)).into();
    };
    let mut rounds: Vec<_> = lines.iter().map(|d| d.round).collect();
    rounds.dedup();
    column![
        ui.body(words.fill(id::HOME_COUNTS, &[("rounds", &rounds.len()), ("lines", &lines.len())])),
        ui.body(accuracy_line(words, id::HOME_RIGHT, &accuracy, 0)),
        ui.body(gaps_line(words, &gaps)),
        correct_keys(ui, lines.iter().map(|d| &d.analysis)),
    ]
    .spacing(6)
    .into()
}
