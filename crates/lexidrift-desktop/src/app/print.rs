//! Saving the report on the screen as a PDF.

use super::{App, Message, Screen};
use crate::print::{self, pdf};
use iced::Task;
use iced::futures::channel::oneshot;
use lexidrift_i18n::id;

impl App {
    pub(super) fn print(&mut self) -> Task<Message> {
        let page = match &self.screen {
            Screen::Report(screen) => print::round(self, screen),
            Screen::Reports(_) => print::all(self),
            _ => return Task::none(),
        };
        let Some(store) = self.store.clone() else {
            self.notice = Some(self.words().text(id::NOTICE_NO_FOLDER).to_owned());
            return Task::none();
        };
        if std::mem::replace(&mut self.printing, true) {
            return Task::none();
        }
        self.notice = None;
        let work = async move {
            let (done, result) = oneshot::channel();
            std::thread::spawn(move || {
                let saved = pdf::save(&store, &page, &jiff::Zoned::now());
                let _ = done.send(saved.and_then(|s| pdf::open(s.path()).map(|()| s)));
            });
            result.await.unwrap_or_else(|e| Err(e.to_string()))
        };
        Task::perform(work, Message::Printed)
    }

    pub(super) fn printed(&mut self, result: Result<pdf::Saved, String>) {
        self.printing = false;
        self.notice = match result {
            Ok(saved) => {
                let text = match saved {
                    pdf::Saved::Pdf(_) => id::PRINT_SAVED,
                    pdf::Saved::Page(_) => id::PRINT_NO_EDGE,
                };
                Some(self.words().fill(text, &[("path", &saved.path().display())]))
            }
            Err(e) => self.problem(id::PRINT_FAILED, &e),
        };
    }
}
