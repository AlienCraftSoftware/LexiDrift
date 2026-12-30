//! The test pad: the system keyboard's behaviour in a box of our own, with the reason for every word.
//! Nothing typed here is saved.

use super::{App, Message, Screen};
use iced::widget::text_editor::{Action, Content, Cursor, Edit, Position};
use iced::{Task, widget};
use lexidrift_core::correct::{Dictionary, Reason, reason};
use lexidrift_core::keyboard::KeyboardMode;
use lexidrift_core::live::{Act, By, Change, Help, Live, Model, last_word};
use lexidrift_model::CommonTypos;

pub const PAD: &str = "pad";
/// More would only push the latest ones around.
const MOST_LINES: usize = 50;

#[derive(Default)]
pub struct PadScreen {
    pub mode: KeyboardMode,
    pub suggest: bool,
    /// Whether common typos are fixed too, as chosen in the options.
    typos: bool,
    pub text: Content,
    /// The word on offer, until the next key.
    pub offer: Option<String>,
    /// The newest one first.
    pub log: Vec<PadLine>,
    live: Live,
}

/// What happened to a word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PadLine {
    pub typed: String,
    /// What it became, or could have become.
    pub word: Option<String>,
    pub did: Did,
    /// `None` where the person decided.
    pub reason: Option<Reason>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Did {
    Fixed,
    Offered,
    Taken,
    Undone,
    LeftAlone,
    /// The keyboard would have learned this.
    Noticed,
}

#[derive(Debug, Clone)]
pub enum PadChange {
    Mode(KeyboardMode),
    Suggest,
    Space,
    Backspace,
    Tab,
    /// Every other key, and the mouse.
    Edit(Action),
    Clear,
    Copy,
}

impl App {
    pub(super) fn open_pad(&mut self) -> Task<Message> {
        let settings = self.keyboard_settings();
        self.screen = Screen::Pad(Box::new(PadScreen {
            mode: settings.mode,
            suggest: settings.suggest,
            typos: settings.fix_typos,
            ..PadScreen::default()
        }));
        widget::operation::focus(PAD)
    }

    pub(super) fn change_pad(&mut self, change: PadChange) -> Task<Message> {
        if let PadChange::Copy = change {
            let Screen::Pad(pad) = &self.screen else { return Task::none() };
            return iced::clipboard::write(crate::screens::pad_report(self.words(), pad));
        }
        let lang = &self.layouts.iter().find(|l| l.id == self.settings.layout).expect("known layout").lang;
        let keyboard = self.keyboards.iter().find(|k| k.lang == *lang);
        let list = self.word_lists.get(lang).and_then(|list| list.as_deref());
        if let Screen::Pad(pad) = &mut self.screen {
            let model = self.model.as_ref().map(|running| &*running.helper as &dyn Model);
            let typos = pad.typos.then_some(&CommonTypos as &dyn Model);
            let help = list.map(|dictionary| Help { lang, keyboard, dictionary, typos, model });
            pad.change(change, help);
        }
        widget::operation::focus(PAD)
    }

    /// The words of the language in use, or `None` when the computer has no list for it.
    pub fn word_list(&self) -> Option<&dyn Dictionary> {
        self.word_lists.get(&self.layout().lang)?.as_deref()
    }
}

impl PadScreen {
    /// Follows the drivers: the same calls to [`Live`] for the same keys.
    fn change(&mut self, change: PadChange, help: Option<Help>) {
        match change {
            PadChange::Mode(mode) => self.mode = mode,
            PadChange::Suggest => self.suggest = !self.suggest,
            PadChange::Clear => {
                let Self { mode, suggest, typos, .. } = *self;
                *self = Self { mode, suggest, typos, ..Self::default() };
            }
            PadChange::Space => self.space(help),
            PadChange::Backspace => self.backspace(),
            PadChange::Tab => self.tab(),
            PadChange::Edit(action) => {
                match action {
                    Action::Move(_) | Action::Edit(Edit::Enter | Edit::Delete) => self.live.left(),
                    Action::Edit(_) | Action::Select(_) | Action::SelectAll => self.live.moved_on(),
                    // The drivers hear nothing from the mouse either.
                    _ => return self.text.perform(action),
                }
                self.offer = None;
                self.text.perform(action);
            }
            PadChange::Copy => {}
        }
    }

    fn space(&mut self, help: Option<Help>) {
        self.live.moved_on();
        self.offer = None;
        let insert = Action::Edit(Edit::Insert(' '));
        let (Some(help), None) = (help, self.text.cursor().selection) else {
            return self.text.perform(insert);
        };
        let (before, after) = self.around();
        let done = self.live.on_space((self.mode, self.suggest), help, &before, after);
        if let Some((typed, word)) = done.noticed {
            self.log(PadLine { typed, word: Some(word), did: Did::Noticed, reason: None });
        }
        let typed = last_word(&before).1.to_owned();
        let (known, reason) = reason(help.keyboard, help.dictionary, &typed);
        let reason = match done.by {
            Some(By::Typos) => Reason::CommonTypo,
            Some(By::Model) => Reason::Model,
            Some(By::Habits) | None => reason,
        };
        let (did, word) = match &done.act {
            Act::Fix(change) => (Did::Fixed, Some(change.insert.trim_end().to_owned())),
            Act::Offer(change) => (Did::Offered, Some(change.insert.trim_end().to_owned())),
            Act::Type => (Did::LeftAlone, known),
        };
        if !typed.is_empty() {
            self.log(PadLine { typed, word: word.clone(), did, reason: Some(reason) });
        }
        match done.act {
            Act::Fix(change) => {
                self.apply(&change);
                self.live.fixed(change);
            }
            Act::Offer(change) => {
                self.offer = word;
                self.live.offer(change);
                self.text.perform(insert);
            }
            Act::Type => self.text.perform(insert),
        }
    }

    fn backspace(&mut self) {
        self.offer = None;
        let change = if self.text.cursor().selection.is_none() {
            self.live.on_backspace(self.mode, &self.around().0)
        } else {
            None
        };
        if let Some(change) = change {
            self.apply(&change);
            self.live.undone();
            self.log_change(&change, Did::Undone);
        } else {
            self.live.moved_on();
            self.text.perform(Action::Edit(Edit::Backspace));
        }
    }

    fn tab(&mut self) {
        let change = self.offer.take().and_then(|_| self.live.accept(&self.around().0));
        if let Some(change) = change {
            self.apply(&change);
            self.log_change(&change, Did::Taken);
            self.live.fixed(change);
        } else {
            self.live.left();
        }
    }

    /// The line before the cursor, and the character behind it.
    fn around(&self) -> (String, Option<char>) {
        let Position { line, column } = self.text.cursor().position;
        let text = self.text.line(line).map(|line| line.text.into_owned()).unwrap_or_default();
        let (before, after) = text.split_at_checked(column).unwrap_or((&text, ""));
        (before.to_owned(), after.chars().next())
    }

    fn apply(&mut self, change: &Change) {
        let end = self.text.cursor().position;
        let start = Position { column: end.column.saturating_sub(change.remove.len()), ..end };
        self.text.move_to(Cursor { position: end, selection: Some(start) });
        self.text.perform(Action::Edit(Edit::Paste(change.insert.clone().into())));
    }

    fn log_change(&mut self, change: &Change, did: Did) {
        let [typed, word] = [&change.remove, &change.insert].map(|text| text.trim_end().to_owned());
        self.log(PadLine { typed, word: Some(word), did, reason: None });
    }

    fn log(&mut self, line: PadLine) {
        self.log.insert(0, line);
        self.log.truncate(MOST_LINES);
    }
}
