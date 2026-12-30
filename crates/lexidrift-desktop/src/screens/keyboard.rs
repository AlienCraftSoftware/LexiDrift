//! The options: what the system keyboard does in other programs, and the icon by the clock.

use crate::app::{App, KeyboardChange, KeyboardScreen, Message, Setting};
use crate::tray::mode_name;
use crate::ui::Ui;
use iced::widget::{Column, column, row, scrollable, space};
use iced::{Center, Element, Fill};
use lexidrift_core::keyboard::KeyboardMode;
use lexidrift_i18n::{Text, id};

pub fn view<'a>(app: &'a App, screen: &'a KeyboardScreen) -> Element<'a, Message> {
    let ui = app.ui();
    let words = |text| ui.words.text(text);
    let header = row![
        ui.title(words(id::OPTIONS_TITLE), Message::Home),
        space().width(Fill),
        ui.button(words(id::COMMON_HOME), Message::Home),
    ]
    .align_y(Center);
    let content = if crate::HAS_KEYBOARD {
        keyboard(app, screen)
    } else {
        column![ui.button(words(id::PAD_TITLE), Message::OpenPad)]
    };
    column![
        header,
        scrollable(content.spacing(24).padding(iced::padding::right(16))).height(Fill).width(Fill).spacing(8)
    ]
    .spacing(20)
    .into()
}

/// Everything about the system keyboard, and the icon by the clock that belongs to it.
fn keyboard<'a>(app: &'a App, screen: &'a KeyboardScreen) -> Column<'a, Message> {
    let ui = app.ui();
    let words = |text| ui.words.text(text);
    let modes = KeyboardMode::ALL.map(|mode| mode_line(ui, mode, screen.settings.mode == mode));
    let typos = Message::Keyboard(KeyboardChange::FixTypos);
    let suggest = Message::Keyboard(KeyboardChange::Suggest);
    let tray = Message::Set(Setting::CloseToTray(!app.settings.close_to_tray));
    let sentences = Message::Keyboard(KeyboardChange::KeepSentences);
    let ways = [false, true].map(|model| way_line(ui, model, screen.settings.use_model == model));
    let keep = Message::Keyboard(KeyboardChange::KeepMisspelled);
    column![
        ui.section(
            words(id::KEYBOARD_TITLE),
            vec![
                ui.body(words(id::KEYBOARD_ABOUT)).into(),
                ui.button(words(id::PAD_TITLE), Message::OpenPad).into(),
            ]
        ),
        ui.section(words(id::KEYBOARD_MODE), modes.into()),
        ui.section(
            words(id::KEYBOARD_TYPOS),
            vec![
                ui.switch(words(id::KEYBOARD_TYPOS_ABOUT), screen.settings.fix_typos, typos),
                ui.small(words(id::KEYBOARD_TYPOS_MORE)).into(),
            ]
        ),
        ui.section(
            words(id::MODEL_TITLE),
            ways.into_iter().chain([ui.small(words(id::MODEL_MORE)).into()]).collect()
        ),
        ui.section(
            words(id::KEYBOARD_SUGGEST),
            vec![
                ui.switch(words(id::KEYBOARD_SUGGEST_ABOUT), screen.settings.suggest, suggest),
                ui.small(words(id::KEYBOARD_SPELLING_MORE)).into(),
            ]
        ),
        ui.section(
            words(id::USAGE_WORDS),
            vec![
                ui.switch(words(id::USAGE_KEEP), screen.settings.keep_misspelled, keep),
                ui.small(words(id::USAGE_KEEP_MORE)).into(),
            ]
        ),
        ui.section(
            words(id::MODEL_SENTENCES),
            vec![
                ui.switch(words(id::MODEL_SENTENCES_ABOUT), screen.settings.keep_sentences, sentences),
                ui.small(words(id::MODEL_SENTENCES_MORE)).into(),
            ]
        ),
        ui.section(
            words(id::OPTIONS_TRAY),
            vec![ui.switch(words(id::OPTIONS_TRAY_ABOUT), app.settings.close_to_tray, tray)]
        ),
        ui.section(words(id::KEYBOARD_OFF_IN), off_in(ui, screen)),
        ui.section(
            words(id::KEYBOARD_PRIVACY),
            vec![
                ui.body(words(id::KEYBOARD_PRIVACY_TYPING)).into(),
                ui.body(words(id::KEYBOARD_PRIVACY_WORDS)).into(),
                data(ui, screen.deleting),
            ]
        ),
    ]
}

/// Opens the folder, and deletes what the keyboard collected after asking once more.
fn data<'a>(ui: Ui, deleting: bool) -> Element<'a, Message> {
    let button = |text, change| ui.button(ui.words.text(text), Message::Keyboard(change));
    if deleting {
        let answers = row![
            button(id::DATA_KEEP, KeyboardChange::AskDelete(false)),
            button(id::DATA_DELETE_YES, KeyboardChange::Delete),
        ];
        return column![ui.ink(ui.words.text(id::DATA_ASK), ui.tokens.bad), answers.spacing(12)]
            .spacing(8)
            .into();
    }
    row![
        button(id::DATA_FOLDER, KeyboardChange::OpenFolder),
        button(id::DATA_DELETE, KeyboardChange::AskDelete(true)),
    ]
    .spacing(12)
    .into()
}

/// A mode to choose, with what it does beside it.
fn mode_line<'a>(ui: Ui, mode: KeyboardMode, chosen: bool) -> Element<'a, Message> {
    line(ui, (mode_name(mode), about(mode)), 150, chosen, KeyboardChange::Mode(mode))
}

/// Only the habits, or the model too.
fn way_line<'a>(ui: Ui, model: bool, chosen: bool) -> Element<'a, Message> {
    let texts =
        if model { (id::MODEL_ML, id::MODEL_ML_ABOUT) } else { (id::MODEL_HABITS, id::MODEL_HABITS_ABOUT) };
    line(ui, texts, 260, chosen, KeyboardChange::UseModel(model))
}

fn line<'a>(
    ui: Ui,
    (name, about): (Text, Text),
    width: u32,
    chosen: bool,
    change: KeyboardChange,
) -> Element<'a, Message> {
    let choose = Message::Keyboard(change);
    row![
        ui.choice(ui.words.text(name), chosen, choose).width(width),
        ui.body(ui.words.text(about)).width(Fill)
    ]
    .spacing(16)
    .align_y(Center)
    .into()
}

fn about(mode: KeyboardMode) -> Text {
    match mode {
        KeyboardMode::Off => id::KEYBOARD_OFF_ABOUT,
        KeyboardMode::Learning => id::KEYBOARD_LEARNING_ABOUT,
        KeyboardMode::Assistive => id::KEYBOARD_ASSISTIVE_ABOUT,
        KeyboardMode::Both => id::KEYBOARD_BOTH_ABOUT,
    }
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
