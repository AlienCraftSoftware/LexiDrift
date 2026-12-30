//! What the system keyboard does in other programs.

use crate::app::{App, KeyboardChange, KeyboardScreen, Message};
use crate::ui::Ui;
use iced::widget::{column, row, scrollable, space};
use iced::{Center, Element, Fill};
use lexidrift_core::keyboard::KeyboardMode;
use lexidrift_i18n::{Text, id};

pub fn view<'a>(app: &'a App, screen: &'a KeyboardScreen) -> Element<'a, Message> {
    let ui = app.ui();
    let words = |text| ui.words.text(text);
    let header = row![
        ui.text(words(id::KEYBOARD_TITLE), 32.0, ui.tokens.text),
        space().width(Fill),
        ui.button(words(id::COMMON_HOME), Message::Home),
    ]
    .align_y(Center);
    let modes = KeyboardMode::ALL.map(|mode| mode_line(ui, mode, screen.settings.mode == mode));
    let content = column![
        ui.body(words(id::KEYBOARD_ABOUT)),
        ui.section(words(id::KEYBOARD_MODE), modes.into()),
        ui.section(words(id::KEYBOARD_SPELLING), spelling(ui, screen.settings.spelling)),
        ui.section(words(id::KEYBOARD_OFF_IN), off_in(ui, screen)),
        ui.section(
            words(id::KEYBOARD_PRIVACY),
            vec![
                ui.body(words(id::KEYBOARD_PRIVACY_TYPING)).into(),
                ui.body(words(id::KEYBOARD_PRIVACY_WORDS)).into()
            ]
        ),
    ];
    column![header, scrollable(content.spacing(24)).height(Fill).width(Fill).spacing(8)].spacing(20).into()
}

/// A mode to choose, with what it does beside it.
fn mode_line<'a>(ui: Ui, mode: KeyboardMode, chosen: bool) -> Element<'a, Message> {
    let (name, about) = describe(mode);
    let choose = Message::Keyboard(KeyboardChange::Mode(mode));
    row![ui.choice(ui.words.text(name), chosen, choose).width(150), ui.body(ui.words.text(about)).width(Fill)]
        .spacing(16)
        .align_y(Center)
        .into()
}

fn describe(mode: KeyboardMode) -> (Text, Text) {
    match mode {
        KeyboardMode::Off => (id::KEYBOARD_OFF, id::KEYBOARD_OFF_ABOUT),
        KeyboardMode::Learning => (id::KEYBOARD_LEARNING, id::KEYBOARD_LEARNING_ABOUT),
        KeyboardMode::Suggest => (id::KEYBOARD_SUGGEST, id::KEYBOARD_SUGGEST_ABOUT),
        KeyboardMode::Assistive => (id::KEYBOARD_ASSISTIVE, id::KEYBOARD_ASSISTIVE_ABOUT),
        KeyboardMode::Both => (id::KEYBOARD_BOTH, id::KEYBOARD_BOTH_ABOUT),
    }
}

/// Suggestions for words that are not the person's usual mistakes.
fn spelling<'a>(ui: Ui, on: bool) -> Vec<Element<'a, Message>> {
    let choice = |name, value| -> Element<'a, Message> {
        ui.choice(ui.words.text(name), on == value, Message::Keyboard(KeyboardChange::Spelling(value))).into()
    };
    let choices = row![choice(id::KEYBOARD_SPELLING_ON, true), choice(id::KEYBOARD_SPELLING_OFF, false)];
    vec![
        ui.body(ui.words.text(id::KEYBOARD_SPELLING_ABOUT)).into(),
        choices.spacing(8).into(),
        ui.small(ui.words.text(id::KEYBOARD_SPELLING_MORE)).into(),
    ]
}

/// The programs where it is off, and a box to add one.
fn off_in<'a>(ui: Ui, screen: &'a KeyboardScreen) -> Vec<Element<'a, Message>> {
    let change = Message::Keyboard;
    let typed = |name| Message::Keyboard(KeyboardChange::Program(name));
    let add = row![
        ui.input(ui.words.text(id::KEYBOARD_PROGRAM), &screen.program, typed)
            .on_submit(change(KeyboardChange::AddProgram))
            .width(300),
        ui.button(ui.words.text(id::KEYBOARD_ADD), change(KeyboardChange::AddProgram)),
    ];
    let programs = screen.settings.off_in.iter().map(|name| {
        let remove = change(KeyboardChange::RemoveProgram(name.clone()));
        row![ui.body(name).width(300), ui.button(ui.words.text(id::KEYBOARD_REMOVE), remove)]
            .spacing(12)
            .align_y(Center)
            .into()
    });
    programs.chain([add.spacing(12).align_y(Center).into()]).collect()
}
