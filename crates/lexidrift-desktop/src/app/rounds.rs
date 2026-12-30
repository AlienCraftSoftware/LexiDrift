//! One round from the first line to the last, and the user's own text.

use super::{App, Done, Screen, Show, micros, now_ms};
use crate::store::{Book, SessionFile, Store};
use lexidrift_core::analyze::analyze;
use lexidrift_core::plan::{Line, built_in_lines, least_practised, text_line};
use lexidrift_core::record::{Cue, Source, Trial};
use lexidrift_core::text::{clean, split_lines};
use lexidrift_core::trial::ActiveTrial;
use lexidrift_i18n::id;
use std::time::Instant;

const BOOK_LINES: usize = 5;

pub struct Round {
    pub source: Source,
    pub cue: Cue,
    pub lines: Vec<Line>,
    pub index: usize,
    pub trial: ActiveTrial,
    /// The window lost focus, so this line will be started again.
    pub paused: bool,
    pub(super) shown: Instant,
    finished: Vec<Done>,
}

impl App {
    pub(super) fn start_round(&mut self) {
        self.notice = None;
        let layout = self.layout().clone();
        let can_speak = self.speech.can_speak(&layout.lang);
        let cues = match self.settings.cue {
            Some(cue) if cue.is_spoken() && !can_speak => {
                self.notice = Some(self.words().fill(id::NOTICE_NO_VOICE_FOR, &[("keyboard", &layout.name)]));
                return;
            }
            Some(cue) => vec![cue],
            None if can_speak => vec![Cue::See, Cue::Hear, Cue::Both],
            None => vec![Cue::See],
        };
        let sources = match self.settings.source {
            Some(source) => vec![source],
            None => vec![Source::Paragraph, Source::Words, Source::Letters],
        };
        let mut history = Vec::new();
        let mut last = None;
        for d in self.done.iter().filter(|d| d.trial.layout == layout.id) {
            if last != Some(d.round) {
                last = Some(d.round);
                history.push((d.trial.source, d.trial.cue));
            }
        }
        let (source, cue) = least_practised(&history, &sources, &cues);
        let lines = if source == Source::Book {
            self.next_book_lines(&layout.lang, cue)
        } else {
            built_in_lines(source, cue, &layout, &mut self.rng)
        };
        match lines {
            Ok(lines) => {
                self.screen = Screen::Typing(Box::new(Round {
                    source,
                    cue,
                    trial: ActiveTrial::new(&lines[0], &layout, source, cue, self.rounds_done, 0, now_ms()),
                    lines,
                    index: 0,
                    paused: false,
                    shown: Instant::now(),
                    finished: Vec::new(),
                }));
                self.show_line();
            }
            Err(e) => self.notice = Some(e),
        }
    }

    /// Shows the current line from the beginning and starts its clock.
    pub(super) fn show_line(&mut self) {
        let layout = self.layouts.iter().find(|l| l.id == self.settings.layout).expect("known layout");
        let Screen::Typing(round) = &mut self.screen else { return };
        let line = &round.lines[round.index];
        round.trial = ActiveTrial::new(
            line,
            layout,
            round.source,
            round.cue,
            self.rounds_done,
            round.index as u32,
            now_ms(),
        );
        round.shown = Instant::now();
        self.speech.begin_line(round.shown);
        if round.cue.is_spoken() {
            self.say_line();
        }
    }

    pub(super) fn say_line(&self) {
        if let Screen::Typing(round) = &self.screen {
            let spoken = &round.lines[round.index].spoken;
            self.speech.speak(spoken, &self.layout().lang, self.settings.voice_speed);
        }
    }

    pub(super) fn finish_line(&mut self, at: Instant) {
        let layout = self.layout().clone();
        let words = self.words();
        let Screen::Typing(round) = &mut self.screen else { return };
        let empty = ActiveTrial::new(&round.lines[0], &layout, round.source, round.cue, 0, 0, 0);
        let trial = std::mem::replace(&mut round.trial, empty);
        if let Some(trial) = trial.finish(micros(round.shown, at), self.speech.take_marks()) {
            let folder_problem = words.text(id::NOTICE_NO_FOLDER);
            let store = self.store.as_ref().ok_or_else(|| folder_problem.to_owned());
            if let Err(e) = store.and_then(|store| save(store, &mut self.session, &trial)) {
                self.notice = Some(words.fill(id::NOTICE_LINE_UNSAVED, &[("details", &e)]));
            }
            let analysis = analyze(&trial, &layout);
            round.finished.push(Done { round: (self.session_id, self.rounds_done), trial, analysis });
        }
        round.index += 1;
        if round.index < round.lines.len() {
            self.show_line();
        } else {
            self.finish_round();
        }
    }

    pub(super) fn finish_round(&mut self) {
        self.speech.stop();
        let Screen::Typing(round) = std::mem::replace(&mut self.screen, Screen::Home) else { return };
        if round.source == Source::Book {
            let lang = self.layout().lang.clone();
            if let Some(book) = self.settings.books.get_mut(&lang) {
                book.next += round.index;
                self.save_settings();
            }
        }
        if !round.finished.is_empty() {
            self.rounds_done += 1;
            let id = round.finished[0].round;
            self.done.extend(round.finished);
            self.learn();
            self.show(Show::Gauges(id));
        }
    }

    pub(super) fn add_book(&mut self, text: &str) {
        let layout = self.layout().clone();
        let lines = split_lines(&clean(text, &layout));
        if lines.is_empty() {
            self.notice = Some(self.words().fill(id::NOTICE_NO_TEXT, &[("keyboard", &layout.name)]));
            return;
        }
        let Some(store) = &self.store else { return };
        match store.save_book(&lines, &jiff::Zoned::now()) {
            Ok(file) => {
                self.settings.books.insert(layout.lang, Book { file, next: 0 });
                self.settings.source = Some(Source::Book);
                self.save_settings();
                self.notice = Some(self.words().fill(
                    id::NOTICE_TEXT_READY,
                    &[("lines", &self.words().count(id::COMMON_LINES, lines.len() as f64))],
                ));
            }
            Err(e) => self.notice = self.problem(id::NOTICE_TEXT_UNSAVED, &e),
        }
    }

    fn next_book_lines(&self, lang: &str, cue: Cue) -> Result<Vec<Line>, String> {
        let words = self.words();
        let unread = |details: &str| words.fill(id::NOTICE_TEXT_UNREAD, &[("details", &details)]);
        let book = self.settings.books.get(lang).ok_or_else(|| words.text(id::NOTICE_COPY_FIRST))?;
        let lines = self
            .store
            .as_ref()
            .ok_or_else(|| words.text(id::NOTICE_NO_FOLDER))?
            .load_book(book)
            .map_err(|e| unread(&e))?;
        if lines.is_empty() {
            return Err(words.text(id::NOTICE_TEXT_EMPTY).to_owned());
        }
        // After the last line, start again from the top.
        let count = BOOK_LINES.min(lines.len());
        Ok((0..count).map(|i| text_line(&lines[(book.next + i) % lines.len()], cue)).collect())
    }
}

fn save(store: &Store, session: &mut Option<SessionFile>, trial: &Trial) -> Result<(), String> {
    if session.is_none() {
        *session = Some(store.create_session(&jiff::Zoned::now())?);
    }
    session.as_mut().expect("just created").append(trial)
}
