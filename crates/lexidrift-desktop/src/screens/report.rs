//! One round in full, and the list of all rounds.

use super::{correct_keys, everyday, map, map_button, when};
use crate::app::{App, Done, Message, PAGE, ReportScreen, ReportsScreen, RoundScore, Show};
use crate::ui::Ui;
use iced::widget::{Button, Column, column, row, scrollable, space};
use iced::{Center, Element, Fill};
use lexidrift_core::record::{Cue, Source};
use lexidrift_core::score::{Kind, Place};
use lexidrift_i18n::id;

/// The widths of the date and of each number in the list.
const WHEN: f32 = 172.0;
const NUMBER: f32 = 140.0;

pub fn view<'a>(app: &'a App, screen: &'a ReportScreen) -> Element<'a, Message> {
    let ui = app.ui();
    let words = ui.words;
    let (round, score) = (&screen.round, &screen.round.score);
    let header = row![
        ui.title(words.text(id::REPORT_TITLE), Message::Show(screen.back())),
        space().width(Fill),
        print_button(app),
        ui.button(words.text(id::REPORT_ALL), Message::Show(Show::All(PAGE))),
        ui.button(words.text(id::COMMON_HOME), Message::Home),
    ];
    let speed = score.speed.map(|s| words.fill(id::RESULTS_SPEED, &[("speed", &words.number(s, 0))]));
    let counts = [("mistakes", &score.mistakes as _), ("fixed", &score.fixed as _)];
    let summary = column![
        ui.body(when(round.id.0)),
        ui.body(kind_name(app, &round.kind)),
        ui.text(
            words.fill(id::RESULTS_RIGHT, &[("right", &words.percent(score.right))]),
            30.0,
            ui.tokens.text
        ),
        ui.body(words.fill(id::RESULTS_MISTAKES, &counts)),
        speed.map(|s| ui.body(s)),
        correct_keys(ui, screen.lines.iter().map(|d| &d.analysis)),
    ];
    let layout = app.layouts.iter().find(|l| l.id == round.kind.layout);
    // Even one miss is worth a colour here, because one round asks for most letters only once or twice.
    let keyboard = layout.map(|l| map::keyboard::view(ui, &screen.map, l, 1));
    let content = column![
        summary.spacing(8),
        ui.section(words.text(id::REPORT_MISTAKES), mistakes(ui, &screen.lines)),
        keyboard,
        ui.small(words.text(id::REPORT_KEYS)),
        map_button(ui),
    ];
    let header = header.spacing(8).align_y(Center);
    column![header, scrollable(content.spacing(20)).height(Fill).width(Fill).spacing(8)].spacing(20).into()
}

/// Cannot be pressed while a PDF is on its way.
fn print_button(app: &App) -> Button<'_, Message> {
    let name = if app.printing { id::PRINT_SAVING } else { id::PRINT_SAVE };
    app.ui()
        .button(app.words().text(name), Message::Print)
        .on_press_maybe((!app.printing).then_some(Message::Print))
}

fn mistakes(ui: Ui, lines: &[Done]) -> Vec<Element<'_, Message>> {
    let (t, words) = (ui.tokens, ui.words);
    let list = lines.iter().flat_map(|d| &d.analysis.mistakes).map(|m| {
        let what = words.mistake(m);
        if m.corrected {
            ui.ink(words.fill(id::RESULTS_FIXED_IT, &[("mistake", &what)]), t.good).into()
        } else {
            ui.ink(what, t.bad).into()
        }
    });
    let list: Vec<_> = list.collect();
    if list.is_empty() { vec![ui.ink(words.text(id::RESULTS_NO_MISTAKES), t.good).into()] } else { list }
}

/// All rounds, newest first.
pub fn list<'a>(app: &'a App, screen: &'a ReportsScreen) -> Element<'a, Message> {
    let ui = app.ui();
    let words = ui.words;
    let header = row![
        ui.title(words.text(id::REPORT_ALL), Message::Home),
        space().width(Fill),
        (!screen.rounds.is_empty()).then(|| print_button(app)),
        ui.button(words.text(id::COMMON_HOME), Message::Home),
    ]
    .spacing(8)
    .align_y(Center);
    if screen.rounds.is_empty() {
        let everyday = screen.everyday.as_ref().map(|e| everyday::view(ui, e));
        return column![header, everyday, ui.body(words.text(id::REPORT_NONE))].spacing(20).into();
    }
    let everyday = screen.everyday.as_ref().map(|e| everyday::view(ui, e));
    let names = row![
        space().width(Fill),
        ui.small(words.text(id::RESULTS_GAUGE_RIGHT)).width(NUMBER),
        ui.small(words.text(id::RESULTS_GAUGE_SPEED)).width(NUMBER),
    ]
    .spacing(12)
    // Above the numbers: past the edge of a line, and the room for the scroll bar.
    .padding(iced::padding::horizontal(16).right(40));
    let rounds = screen.rounds.iter().take(screen.shown).map(|r| line(app, r));
    let more = (screen.rounds.len() > screen.shown)
        .then(|| ui.button(words.text(id::REPORT_MORE), Message::Show(Show::All(screen.shown + PAGE))));
    let star = row![ui.star(), ui.small(words.text(id::REPORT_STAR))].spacing(8).align_y(Center);
    let rounds = Column::with_children(rounds).push(more).spacing(8).padding(iced::padding::right(16));
    // Together, so that a small window can still show the rounds.
    let content = column![everyday, star, names, rounds].spacing(16);
    column![header, scrollable(content).height(Fill).width(Fill).spacing(8)].spacing(16).into()
}

fn line<'a>(app: &'a App, round: &'a RoundScore) -> Element<'a, Message> {
    let ui = app.ui();
    let words = ui.words;
    let number = |value: String, place| {
        let star = (place == Place::NewBest).then(|| ui.star());
        row![ui.body(value), star].spacing(8).align_y(Center).width(NUMBER)
    };
    let speed = round.score.speed.map(|s| words.number(s, 0)).unwrap_or_default();
    let (text, how, keyboard) = kind_parts(app, &round.kind);
    let kind = column![
        ui.body(words.fill(id::COMMON_BOTH, &[("first", &text), ("second", &how)])),
        ui.small(keyboard),
    ];
    let cells = row![
        ui.body(when(round.id.0)).width(WHEN),
        kind.width(Fill),
        number(words.percent(round.score.right), round.places.right),
        number(speed, round.places.speed),
    ];
    let open = Message::Show(Show::Report { round: round.id, from_list: true });
    ui.line_button(cells.spacing(12).align_y(Center), open).into()
}

/// The text, how it was given, and the keyboard.
fn kind_parts<'a>(app: &'a App, kind: &Kind) -> (&'a str, &'a str, &'a str) {
    let words = app.words();
    let source = match kind.source {
        Source::Paragraph => id::SOURCE_PARAGRAPH,
        Source::Words => id::SOURCE_WORDS,
        Source::Letters => id::SOURCE_LETTERS,
        Source::Book => id::SOURCE_BOOK,
    };
    let cue = match kind.cue {
        Cue::See => id::CUE_SEE,
        Cue::Hear => id::CUE_HEAR,
        Cue::Both => id::CUE_BOTH,
    };
    let layout = app.layouts.iter().find(|l| l.id == kind.layout).map_or("", |l| l.name.as_str());
    (words.text(source), words.text(cue), layout)
}

/// The same in one line.
pub fn kind_name(app: &App, kind: &Kind) -> String {
    let (text, how, keyboard) = kind_parts(app, kind);
    app.words().fill(id::REPORT_KIND, &[("text", &text), ("how", &how), ("keyboard", &keyboard)])
}
