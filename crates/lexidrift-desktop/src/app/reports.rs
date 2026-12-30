//! Every round as a report: the gauges after a round, one round in full, and the list of all of them.

use super::{App, Done, Screen};
use lexidrift_core::map::{Entry, MistakeMap, build};
use lexidrift_core::score::{Kind, Places, Score, places};

/// Unique for each round across all sessions: when the session started, and the round in it.
pub type RoundId = (u64, u32);

/// How many more rounds the list shows at a time.
pub const PAGE: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    Gauges(RoundId),
    /// `from_list` says where the way back goes.
    Report {
        round: RoundId,
        from_list: bool,
    },
    /// The newest of all rounds, this many.
    All(usize),
}

/// One round in short.
pub struct RoundScore {
    pub id: RoundId,
    pub kind: Kind,
    pub score: Score,
    pub places: Places,
}

pub struct ReportScreen {
    pub round: RoundScore,
    /// This was the person's round number so many.
    pub number: usize,
    pub lines: Vec<Done>,
    /// The mistakes of this round alone.
    pub map: MistakeMap,
    pub from_list: bool,
}

impl ReportScreen {
    pub fn back(&self) -> Show {
        if self.from_list { Show::All(PAGE) } else { Show::Gauges(self.round.id) }
    }
}

pub struct ReportsScreen {
    /// Newest first.
    pub rounds: Vec<RoundScore>,
    pub shown: usize,
}

impl App {
    pub(super) fn show(&mut self, show: Show) {
        self.menu = None;
        let screen = match show {
            Show::Gauges(round) => self.report(round, false).map(|r| Screen::Results(Box::new(r))),
            Show::Report { round, from_list } => {
                self.report(round, from_list).map(|r| Screen::Report(Box::new(r)))
            }
            Show::All(shown) => {
                let mut rounds = self.round_scores();
                rounds.reverse();
                Some(Screen::Reports(ReportsScreen { rounds, shown }))
            }
        };
        self.screen = screen.unwrap_or(Screen::Home);
    }

    fn report(&self, round: RoundId, from_list: bool) -> Option<ReportScreen> {
        let mut rounds = self.round_scores();
        let index = rounds.iter().position(|r| r.id == round)?;
        let lines: Vec<Done> = self.done.iter().filter(|d| d.round == round).cloned().collect();
        let layout = self.layouts.iter().find(|l| l.id == rounds[index].kind.layout)?;
        let entries: Vec<Entry> = lines.iter().map(Done::entry).collect();
        let map = build(&entries, layout);
        Some(ReportScreen { round: rounds.swap_remove(index), number: index + 1, lines, map, from_list })
    }

    /// Oldest first.
    pub fn round_scores(&self) -> Vec<RoundScore> {
        let rounds: Vec<_> = self
            .done
            .chunk_by(|a, b| a.round == b.round)
            .map(|lines| {
                let trial = &lines[0].trial;
                let kind = Kind { layout: trial.layout.clone(), source: trial.source, cue: trial.cue };
                (lines[0].round, kind, Score::of(lines.iter().map(|d| &d.analysis)))
            })
            .collect();
        let places = places(rounds.iter().map(|(_, kind, score)| (kind, score)));
        let rounds = rounds.into_iter().zip(places);
        rounds.map(|((id, kind, score), places)| RoundScore { id, kind, score, places }).collect()
    }
}
