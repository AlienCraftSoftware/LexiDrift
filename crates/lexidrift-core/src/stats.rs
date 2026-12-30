//! Summary numbers. The median is there because one long pause would ruin an average.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Summary {
    pub count: usize,
    pub median: f64,
    pub mean: f64,
    /// Sample variance; zero when there is only one value.
    pub variance: f64,
}

/// `None` when there is nothing to summarise, so "no data" never looks like zero.
pub fn summarize(values: &[f64]) -> Option<Summary> {
    let count = values.len();
    if count == 0 {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = (sorted[(count - 1) / 2] + sorted[count / 2]) / 2.0;
    let mean = sorted.iter().sum::<f64>() / count as f64;
    let variance = if count > 1 {
        sorted.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (count - 1) as f64
    } else {
        0.0
    };
    Some(Summary { count, median, mean, variance })
}

/// The range a true rate probably lies in, given `hits` out of `tries` (Wilson score, 95%).
/// Two mistakes in four tries is a much weaker sign than fifty in a hundred, and this shows it.
pub fn likely_rate(hits: usize, tries: usize) -> (f64, f64) {
    if tries == 0 {
        return (0.0, 1.0);
    }
    let z = 1.96_f64;
    let n = tries as f64;
    // A letter can go wrong more than once in one place when it is erased and retried.
    let p = (hits as f64 / n).min(1.0);
    let centre = p + z * z / (2.0 * n);
    let margin = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
    let scale = 1.0 + z * z / n;
    (((centre - margin) / scale).max(0.0), ((centre + margin) / scale).min(1.0))
}
