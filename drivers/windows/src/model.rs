//! Asks the model, which runs in the LexiDrift app and not in here.

use lexidrift_core::live::{Answer, Model, Question};
use lexidrift_core::speed::Part;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Nobody notices this on a key press. An answer that takes longer is not used.
const WAIT: Duration = Duration::from_millis(40);

pub struct App {
    folder: PathBuf,
    /// Windows asks what a key would do before it does it, so the same question comes twice.
    last: RefCell<Option<(Question, Option<Answer>)>>,
    /// How long the newest question took.
    took: Cell<Option<(Part, Duration)>>,
}

impl App {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder, last: RefCell::default(), took: Cell::default() }
    }

    /// How long the question took, once.
    pub fn took(&self) -> Option<(Part, Duration)> {
        self.took.take()
    }

    /// Forgets the words of the last question.
    pub fn forget(&self) {
        self.last.take();
    }
}

impl Model for App {
    fn fix(&self, question: &Question) -> Option<Answer> {
        if let Some((_, answer)) = self.last.borrow().as_ref().filter(|(last, _)| last == question) {
            return answer.clone();
        }
        let started = Instant::now();
        let answer = lexidrift_link::ask(&self.folder, question, WAIT);
        let part = if answer.is_ok() { Part::Asking } else { Part::NoAnswer };
        self.took.set(Some((part, started.elapsed())));
        let answer = answer.ok().flatten();
        self.last.replace(Some((question.clone(), answer.clone())));
        answer
    }
}
