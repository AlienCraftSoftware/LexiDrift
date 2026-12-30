//! Building the mistake map for the screen and for `map.json`.

use super::{App, Done, Period, Screen};
use lexidrift_core::map::{Entry, Graph, MistakeMap, build, graph, shared_key_mistakes};
use lexidrift_i18n::id;
use serde::Serialize;

/// `map.json`: every keyboard, all time.
#[derive(Serialize)]
struct MapFile {
    /// Changes when the shape of the file changes.
    schema: u32,
    about: &'static str,
    maps: Vec<MistakeMap>,
    graphs: Vec<Graph>,
    /// Right key, pressed key: the same slip on more than one keyboard.
    shared_key_mistakes: Vec<(String, String)>,
}

pub struct MapScreen {
    pub period: Period,
    pub map: MistakeMap,
    pub shared: Vec<(String, String)>,
}

impl App {
    pub(super) fn show_map(&mut self, period: Period) {
        let last =
            self.done.iter().filter(|d| d.trial.layout == self.settings.layout).map(|d| d.round.0).max();
        let entries = |wanted: Option<u64>| -> Vec<Entry> {
            self.done
                .iter()
                .filter(|d| wanted.is_none_or(|session| d.round.0 == session))
                .map(Done::entry)
                .collect()
        };
        let all = entries(None);
        let maps: Vec<MistakeMap> = self.layouts.iter().map(|l| build(&all, l)).collect();
        let shared = shared_key_mistakes(&maps);
        let shown = match period {
            Period::AllTime => maps.iter().find(|m| m.layout == self.settings.layout).cloned(),
            Period::LastSession => None,
        }
        .unwrap_or_else(|| build(&entries(last), self.layout()));
        let file = MapFile {
            schema: 1,
            about: "Typing patterns made by LexiDrift from the sessions folder. Not a medical result.",
            graphs: maps.iter().zip(&self.layouts).map(|(m, l)| graph(m, l)).collect(),
            shared_key_mistakes: shared.clone(),
            maps,
        };
        self.notice = self
            .store
            .as_ref()
            .and_then(|s| s.save_map(&file).err())
            .and_then(|e| self.problem(id::NOTICE_MAP_UNSAVED, &e));
        self.screen = Screen::Map(Box::new(MapScreen { period, map: shown, shared }));
    }
}
