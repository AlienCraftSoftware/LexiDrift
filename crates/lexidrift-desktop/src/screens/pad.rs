//! The test pad: type, and see what the system keyboard would do and why.

use crate::app::{App, Did, Message, PAD, PadChange, PadLine, PadScreen, Setting};
use crate::tray::mode_name;
use crate::ui::Ui;
use iced::keyboard::key::{Key, Named};
use iced::widget::text_editor::KeyPress;
use iced::widget::{column, row, scrollable, space};
use iced::{Center, Element, Fill};
use lexidrift_core::correct::Reason;
use lexidrift_core::keyboard::KeyboardMode;
use lexidrift_i18n::{Text, Translator, id};

pub fn view<'a>(app: &'a App, pad: &'a PadScreen) -> Element<'a, Message> {
    let ui = app.ui();
    let words = |text| ui.words.text(text);
    let act = Message::Pad;
    let header = row![
        ui.title(words(id::PAD_TITLE), Message::OpenKeyboard),
        space().width(Fill),
        ui.button(words(id::COMMON_HOME), Message::Home),
    ]
    .align_y(Center);
    let keyboards = app.layouts.iter().map(|l| {
        let choose = Message::Set(Setting::Layout(l.id.clone()));
        ui.choice(l.name.as_str(), l.id == app.settings.layout, choose).into()
    });
    let modes = KeyboardMode::ALL
        .map(|mode| ui.choice(words(mode_name(mode)), pad.mode == mode, act(PadChange::Mode(mode))).into());
    let text = ui.text_box(PAD, words(id::PAD_HINT), &pad.text, |a| Message::Pad(PadChange::Edit(a)), key);
    let below = if app.word_list().is_none() {
        ui.ink(words(id::PAD_NO_LIST), ui.tokens.warn)
    } else if let Some(word) = &pad.offer {
        ui.ink(ui.words.fill(id::PAD_OFFER, &[("word", word)]), ui.tokens.accent)
    } else {
        ui.body("")
    };
    let title = row![
        ui.text(words(id::PAD_WHY), 24.0, ui.tokens.strong),
        space().width(Fill),
        ui.button(words(id::PAD_COPY), act(PadChange::Copy)),
        ui.button(words(id::PAD_CLEAR), act(PadChange::Clear)),
    ];
    let lines = iced::widget::Column::with_children(pad.log.iter().map(|l| line(ui, l))).spacing(8);
    column![
        header,
        ui.body(words(id::PAD_ABOUT)),
        iced::widget::Row::with_children(keyboards).spacing(8),
        iced::widget::Row::with_children(modes).spacing(8),
        ui.switch(words(id::KEYBOARD_SUGGEST_ABOUT), pad.suggest, act(PadChange::Suggest)),
        column![text, below].spacing(8),
        title.spacing(8).align_y(Center),
        scrollable(lines).height(Fill).width(Fill).spacing(8),
    ]
    .spacing(16)
    .into()
}

/// The keys that the system keyboard listens to.
fn key(press: &KeyPress) -> Option<Message> {
    let held = press.modifiers;
    if held.control() || held.alt() || held.logo() {
        return None;
    }
    let change = match press.key {
        Key::Named(Named::Space) => PadChange::Space,
        Key::Named(Named::Backspace) => PadChange::Backspace,
        Key::Named(Named::Tab) => PadChange::Tab,
        _ => return None,
    };
    Some(Message::Pad(change))
}

fn line(ui: Ui, line: &PadLine) -> Element<'_, Message> {
    let (what, why) = (ui.words.text(did(line.did)), line.reason.map(|r| ui.words.text(because(r))));
    row![
        ui.body(pair(line)).width(330),
        ui.body(what).width(170),
        why.map(|why| ui.ink(why, ui.tokens.muted).width(Fill)),
    ]
    .spacing(12)
    .into()
}

fn pair(line: &PadLine) -> String {
    match &line.word {
        Some(word) => format!("{} \u{2192} {word}", line.typed),
        None => line.typed.clone(),
    }
}

/// The same lines as plain text, the oldest first.
pub fn report(words: Translator, pad: &PadScreen) -> String {
    let mut text = format!("{}, {}: ", words.text(mode_name(pad.mode)), words.text(id::KEYBOARD_SUGGEST));
    text += if pad.suggest { "+\n" } else { "-\n" };
    for line in pad.log.iter().rev() {
        text += &format!("{}\t{}", pair(line), words.text(did(line.did)));
        if let Some(reason) = line.reason {
            text += &format!("\t{}", words.text(because(reason)));
        }
        text.push('\n');
    }
    text
}

fn did(did: Did) -> Text {
    match did {
        Did::Fixed => id::PAD_FIXED,
        Did::Offered => id::PAD_OFFERED,
        Did::Taken => id::PAD_TAKEN,
        Did::Undone => id::PAD_UNDONE,
        Did::LeftAlone => id::PAD_LEFT,
        Did::Noticed => id::PAD_NOTICED,
    }
}

fn because(reason: Reason) -> Text {
    match reason {
        Reason::OwnMistake => id::PAD_OWN_MISTAKE,
        Reason::LetterHabit => id::PAD_LETTER_HABIT,
        Reason::CommonTypo => id::PAD_TYPO,
        Reason::Model => id::PAD_MODEL,
        Reason::WordList => id::PAD_WORD_LIST,
        Reason::RealWord => id::PAD_REAL_WORD,
        Reason::NothingFits => id::PAD_NOTHING_FITS,
    }
}
