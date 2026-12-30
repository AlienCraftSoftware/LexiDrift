//! How long LexiDrift itself takes. It holds no times and no text, only how many fell into each of twelve
//! steps, so it stays equally small however much someone types.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

/// Each step is twice as long as the one before: under a quarter of a millisecond, under a half, and so on.
/// The last one holds everything slower.
const STEPS: usize = 12;
const FIRST_MS: f64 = 0.25;
/// Older days are dropped, so the file cannot grow either.
const DAYS: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    /// Everything the keyboard does at a Space, with waiting for the model.
    Keyboard,
    /// The keyboard asked the app, and got an answer in time.
    Asking,
    /// It asked and got none: the app is closed or too slow.
    NoAnswer,
    /// The model itself, for one word.
    Model,
    /// The app learns again from all rounds.
    Learning,
    /// The app starts.
    Start,
}

impl Part {
    pub const ALL: [Self; 6] =
        [Self::Keyboard, Self::Asking, Self::NoAnswer, Self::Model, Self::Learning, Self::Start];
}

/// How many took how long.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Times([u32; STEPS]);

impl Times {
    pub fn add(&mut self, time: Duration) {
        let ms = time.as_secs_f64() * 1000.0;
        let step = (0..STEPS - 1).find(|step| ms < limit(*step)).unwrap_or(STEPS - 1);
        self.0[step] = self.0[step].saturating_add(1);
    }

    pub fn merge(&mut self, more: &Self) {
        self.0.iter_mut().zip(more.0).for_each(|(n, more)| *n = n.saturating_add(more));
    }

    pub fn count(&self) -> u64 {
        self.0.iter().map(|n| u64::from(*n)).sum()
    }

    /// The milliseconds that this share of them stayed under. `None` when there are none, or when it is
    /// in the last step, which has no end.
    pub fn under(&self, share: f64) -> Option<f64> {
        let wanted = (self.count() as f64 * share).ceil().max(1.0) as u64;
        let mut seen = 0;
        (0..STEPS - 1).find_map(|step| {
            seen += u64::from(self.0[step]);
            (seen >= wanted).then(|| limit(step))
        })
    }

    /// Where the last step starts.
    pub fn longest() -> f64 {
        limit(STEPS - 2)
    }
}

fn limit(step: usize) -> f64 {
    FIRST_MS * f64::from(1 << step)
}

/// Saved as `speed.json`: a date such as `2026-12-29`, then a part, then the steps.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Speed {
    pub days: BTreeMap<String, BTreeMap<Part, Times>>,
}

impl Speed {
    pub fn add(&mut self, day: &str, part: Part, time: Duration) {
        self.days.entry(day.to_owned()).or_default().entry(part).or_default().add(time);
        self.drop_old();
    }

    pub fn merge(&mut self, more: &Self) {
        for (day, parts) in &more.days {
            let mine = self.days.entry(day.clone()).or_default();
            parts.iter().for_each(|(part, times)| mine.entry(*part).or_default().merge(times));
        }
        self.drop_old();
    }

    fn drop_old(&mut self) {
        while self.days.len() > DAYS {
            self.days.pop_first();
        }
    }

    pub fn total(&self, part: Part) -> Times {
        let mut total = Times::default();
        self.days.values().filter_map(|parts| parts.get(&part)).for_each(|times| total.merge(times));
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(ms: f64) -> Duration {
        Duration::from_secs_f64(ms / 1000.0)
    }

    #[test]
    fn says_how_long_most_took() {
        let mut times = Times::default();
        assert_eq!(times.under(0.5), None);
        (0..90).for_each(|_| times.add(ms(0.3)));
        (0..10).for_each(|_| times.add(ms(6.0)));
        assert_eq!((times.under(0.5), times.under(0.95)), (Some(0.5), Some(8.0)));
        (0..200).for_each(|_| times.add(ms(9_000.0)));
        assert_eq!(times.under(0.5), None, "slower than can be told");
        assert_eq!((times.count(), Times::longest()), (300, 256.0));
    }

    #[test]
    fn it_never_grows() {
        let mut speed = Speed::default();
        for day in 0..100 {
            let mut one = Speed::default();
            for part in Part::ALL {
                (0..1000).for_each(|i| one.add(&format!("2026-{day:03}"), part, ms(f64::from(i))));
            }
            speed.merge(&one);
        }
        assert_eq!(speed.days.len(), DAYS);
        assert_eq!(speed.days.keys().next().unwrap(), "2026-070", "the oldest go first");
        let json = serde_json::to_string(&speed).unwrap();
        assert!(json.len() < 15_000, "{}", json.len());
        assert_eq!(serde_json::from_str::<Speed>(&json).unwrap(), speed);
        assert_eq!(speed.total(Part::Model).count(), 30_000);
    }
}
