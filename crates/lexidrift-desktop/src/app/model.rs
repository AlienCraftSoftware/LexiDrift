//! The model, for this app and for the system keyboard. It is only loaded while the person wants it.

use super::{App, today};
use crate::store::Store;
use lexidrift_core::feedback::{Swaps, swaps};
use lexidrift_core::live::{Answer, Model, Question};
use lexidrift_core::speed::{Part, Speed};
use lexidrift_i18n::id;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// Writing at every word would be a lot of work for the disk.
const SAVE_EVERY: Duration = Duration::from_secs(20);

pub struct Helper {
    model: lexidrift_model::Model,
    store: Store,
    /// Read again when the person made another correction.
    own: Mutex<Option<(Option<SystemTime>, String, Swaps)>>,
    /// Not saved yet, and when it was saved last.
    speed: Mutex<(Speed, Instant)>,
}

impl Model for Helper {
    fn fix(&self, question: &Question) -> Option<Answer> {
        let mut own = self.own.lock().ok()?;
        let changed = self.store.feedback_changed();
        if !own.as_ref().is_some_and(|(at, lang, _)| *at == changed && *lang == question.lang) {
            let lines = self.store.load_feedback();
            let found = swaps(&question.lang, &lines, &self.store.load_noticed());
            *own = Some((changed, question.lang.clone(), found));
        }
        self.model.fix(question, &own.as_ref()?.2)
    }
}

impl Helper {
    /// Answers the system keyboard, and times it.
    #[cfg(windows)]
    fn answer(&self, question: &Question) -> Option<Answer> {
        let started = Instant::now();
        let answer = self.fix(question);
        if let Ok(mut speed) = self.speed.lock() {
            speed.0.add(&today(), Part::Model, started.elapsed());
            if speed.1.elapsed() >= SAVE_EVERY {
                self.save(&mut speed);
            }
        }
        answer
    }

    /// Like the keyboard, it keeps no numbers in the modes that do not learn.
    fn save(&self, (speed, saved): &mut (Speed, Instant)) {
        if !speed.days.is_empty() && self.store.load_keyboard().mode.learns() {
            let _ = self.store.add_speed(speed);
        }
        *speed = Speed::default();
        *saved = Instant::now();
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        if let Ok(mut speed) = self.speed.lock() {
            self.save(&mut speed);
        }
    }
}

/// The model while it is in use. Dropping it also stops answering the keyboard.
pub struct Running {
    pub helper: Arc<Helper>,
    #[cfg(windows)]
    _server: lexidrift_link::Server,
}

impl Running {
    fn start(store: Store) -> Result<Self, String> {
        let model = lexidrift_model::Model::open(store.dir())?;
        let helper = Arc::new(Helper {
            model,
            store,
            own: Mutex::default(),
            speed: Mutex::new((Speed::default(), Instant::now())),
        });
        #[cfg(windows)]
        let _server = {
            let answers = helper.clone();
            lexidrift_link::Server::start(helper.store.dir(), move |question| answers.answer(question))
                .map_err(|e| e.message())?
        };
        Ok(Self {
            helper,
            #[cfg(windows)]
            _server,
        })
    }
}

impl App {
    /// Notes how long a part of the app took.
    pub(super) fn time(&self, part: Part, since: Instant) {
        let mut speed = Speed::default();
        speed.add(&today(), part, since.elapsed());
        let _ = self.store.as_ref().and_then(|store| store.add_speed(&speed));
    }

    /// Loads the model, or lets it go, whichever the person chose.
    pub(super) fn update_model(&mut self) {
        let wanted = self.keyboard_settings().use_model;
        if !wanted {
            self.model = None;
        } else if self.model.is_none()
            && let Some(store) = self.store.clone()
        {
            match Running::start(store) {
                Ok(running) => self.model = Some(running),
                Err(e) => self.notice = self.problem(id::MODEL_FAILED, &e),
            }
        }
    }
}
