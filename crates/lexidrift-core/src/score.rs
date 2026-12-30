//! How a round went, and how it compares with the same person's earlier rounds of the same kind.

use crate::analyze::{Analysis, first_try_accuracy};
use crate::record::{Cue, Source};
use std::collections::BTreeMap;

/// Five characters count as one word, the usual typing measure.
pub const WORD: f64 = 5.0;
/// A round stopped before this many lines says too little: one lucky line would stay the best for ever.
pub const ENOUGH_LINES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Score {
    pub lines: usize,
    /// Percent of the letters that were right first time.
    pub right: f64,
    /// Words a minute. `None` when nothing was typed.
    pub speed: Option<f64>,
    pub mistakes: usize,
    /// Mistakes the person noticed and fixed.
    pub fixed: usize,
}

impl Score {
    pub fn of<'a>(lines: impl Iterator<Item = &'a Analysis> + Clone) -> Self {
        let typed: usize = lines.clone().map(|l| l.typed_chars.saturating_sub(1)).sum();
        let minutes = lines.clone().map(|l| l.typing_ms).sum::<f64>() / 60_000.0;
        let mistakes = lines.clone().flat_map(|l| &l.mistakes);
        Self {
            lines: lines.clone().count(),
            right: first_try_accuracy(lines) * 100.0,
            speed: (minutes > 0.0).then(|| typed as f64 / WORD / minutes),
            mistakes: mistakes.clone().count(),
            fixed: mistakes.filter(|m| m.corrected).count(),
        }
    }
}

/// Rounds are compared only within a kind: hearing a line is not the same task as seeing it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Kind {
    pub layout: String,
    pub source: Source,
    pub cue: Cue,
}

/// One value beside the best of the rounds before it. Whole numbers, because that is what a person sees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// Stopped early, so it is not compared.
    TooShort,
    First,
    NewBest,
    /// As good as the best.
    Level,
    Below {
        best: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Places {
    pub right: Place,
    pub speed: Place,
}

/// The place of every round when it was typed, oldest round first. A later round never takes a best away.
pub fn places<'a>(rounds: impl IntoIterator<Item = (&'a Kind, &'a Score)>) -> Vec<Places> {
    let mut bests: BTreeMap<&Kind, (Option<f64>, Option<f64>)> = BTreeMap::new();
    let rounds = rounds.into_iter().map(|(kind, score)| {
        if score.lines < ENOUGH_LINES {
            return Places { right: Place::TooShort, speed: Place::TooShort };
        }
        let (right, speed) = bests.entry(kind).or_default();
        Places {
            right: place(right, score.right),
            speed: score.speed.map_or(Place::TooShort, |s| place(speed, s)),
        }
    });
    rounds.collect()
}

fn place(best: &mut Option<f64>, value: f64) -> Place {
    let value = value.round();
    let Some(before) = *best else {
        *best = Some(value);
        return Place::First;
    };
    if value > before {
        *best = Some(value);
        Place::NewBest
    } else if value == before {
        Place::Level
    } else {
        Place::Below { best: before }
    }
}
