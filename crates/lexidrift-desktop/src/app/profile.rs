//! Keeps `profile.json`, the personal corrections, up to date with the rounds, and with the words the
//! system keyboard noticed.

use super::{App, Done};
use lexidrift_core::correct::Dictionary;
use lexidrift_core::layout::Layout;
use lexidrift_core::map::Entry;
use lexidrift_core::profile::{KeyboardProfile, Profile, learn};
use lexidrift_core::speed::Part;
use lexidrift_i18n::id;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

/// The computer's word lists, by language. `None` for a language it has no list for.
pub(super) type WordLists = BTreeMap<String, Option<Box<dyn Dictionary>>>;

pub(super) fn word_lists(layouts: &[Layout], folder: &Path) -> WordLists {
    layouts
        .iter()
        .map(|l| (l.lang.clone(), lexidrift_words::open(&l.lang, &folder.join("dictionaries"))))
        .collect()
}

impl App {
    /// Learns again from every round on the keyboards that were used, and saves the result.
    pub(super) fn learn(&mut self) {
        let started = Instant::now();
        let entries: Vec<Entry> = self.done.iter().map(Done::entry).collect();
        let noticed = self.store.as_ref().map(crate::store::Store::load_noticed).unwrap_or_default().words;
        let used = self.layouts.iter().filter(|l| {
            entries.iter().any(|e| e.trial.layout == l.id) || noticed.iter().any(|w| w.lang == l.lang)
        });
        let keyboards: Vec<KeyboardProfile> = used
            .map(|l| {
                learn(&entries, &noticed, l, self.word_lists.get(&l.lang).and_then(|list| list.as_deref()))
            })
            .collect();
        if keyboards.is_empty() {
            return;
        }
        let profile = Profile::new(keyboards);
        if let Some(Err(e)) = self.store.as_ref().map(|s| s.save_profile(&profile)) {
            self.notice = self.problem(id::NOTICE_PROFILE_UNSAVED, &e);
        }
        self.keyboards = profile.keyboards;
        self.time(Part::Learning, started);
    }
}
