//! Turns a saved [`Trial`] into measurements and a list of mistakes with their causes laid bare:
//! which letter, where in the word, and how far the finger was from the right key.

use crate::align::{Op, align};
use crate::layout::{Layout, key_position};
use crate::record::{Cue, Trial};
use crate::text::is_punctuation;
use crate::trial::apply;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MistakeKind {
    /// Right letters, wrong order: `teh`.
    Swapped,
    /// Another character instead.
    Wrong,
    /// Right letter, wrong capital.
    WrongCase,
    Missed,
    Extra,
    /// A character typed twice in a row.
    Doubled,
    /// A whole word left out, usually forgotten and not mistyped.
    SkippedWord,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Mistake {
    pub kind: MistakeKind,
    /// What should have been there. Empty for extra characters.
    pub expected: String,
    /// What was typed. Empty for missed characters.
    pub typed: String,
    /// The word it happened in, and the character position inside it.
    pub word: String,
    pub position: usize,
    /// The whole word as it was typed, such as `teh`. `None` if it was erased before the word was finished.
    pub typed_word: Option<String>,
    /// For a wrong character: how far the pressed key is from the right one, in key widths.
    /// `(right, down)`, so `(-1, 0)` is one key to the left.
    pub offset: Option<(f32, f32)>,
    /// The user noticed and erased it.
    pub corrected: bool,
    /// Index into the target text.
    pub at: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analysis {
    pub mistakes: Vec<Mistake>,
    pub target_chars: usize,
    /// From the cue (text shown, or voice starting) to the first key.
    pub response_ms: Option<f64>,
    /// The time from each key to the next.
    pub intervals: Vec<Interval>,
    /// How long each key was held.
    pub holds_ms: Vec<f64>,
    /// From the first key to the last.
    pub typing_ms: f64,
    pub typed_chars: usize,
    /// Letters typed right first time, without the key that starts the clock.
    pub timed_correct_keys: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Interval {
    pub from: String,
    pub to: String,
    pub ms: f64,
}

/// Letters right first time for each second of typing, with the time spent fixing counted in.
pub fn correct_keys_per_second<'a>(lines: impl Iterator<Item = &'a Analysis>) -> Option<f64> {
    let (keys, ms) = lines.fold((0, 0.0), |(keys, ms), l| (keys + l.timed_correct_keys, ms + l.typing_ms));
    (ms > 0.0).then(|| keys as f64 / ms * 1000.0)
}

/// Share of all these lines together that was right first time.
pub fn first_try_accuracy<'a>(lines: impl Iterator<Item = &'a Analysis>) -> f64 {
    let (wrong, chars) = lines.fold((0, 0), |(w, c), l| (w + l.wrong_chars(), c + l.target_chars));
    ratio(wrong, chars)
}

impl Analysis {
    pub fn intervals_ms(&self) -> Vec<f64> {
        self.intervals.iter().map(|i| i.ms).collect()
    }

    /// Share of the line that was right first time, before any fixing.
    pub fn first_try_accuracy(&self) -> f64 {
        ratio(self.wrong_chars(), self.target_chars)
    }

    fn wrong_chars(&self) -> usize {
        self.mistakes.iter().map(Mistake::weight).sum()
    }

    /// Share of the line that was right at the end.
    pub fn final_accuracy(&self) -> f64 {
        let left = self.mistakes.iter().filter(|m| !m.corrected).map(Mistake::weight).sum();
        ratio(left, self.target_chars)
    }
}

fn ratio(mistakes: usize, chars: usize) -> f64 {
    (1.0 - mistakes as f64 / chars.max(1) as f64).max(0.0)
}

/// A typed character and the key that made it.
#[derive(Clone)]
struct Typed {
    c: char,
    code: String,
}

pub fn analyze(trial: &Trial, layout: &Layout) -> Analysis {
    // A listener cannot hear capitals or commas, so they are not held against them.
    let lenient = trial.cue == Cue::Hear;
    let target: Vec<char> = trial.target.chars().collect();

    let mut mistakes: Vec<Mistake> = Vec::new();
    let mut buffer: Vec<Typed> = Vec::new();
    let mut before_erasing: Option<Vec<Typed>> = None;
    let mut corrected = Vec::new();
    for key in trial.keys.iter().filter(|k| k.down) {
        if key.code == "Backspace" {
            before_erasing.get_or_insert_with(|| buffer.clone());
            buffer.pop();
        } else if let Some(text) = &key.text {
            if let Some(attempt) = before_erasing.take() {
                corrected.push((attempt, buffer.len()));
            }
            buffer.extend(text.chars().map(|c| Typed { c, code: key.code.clone() }));
        }
    }
    if let Some(attempt) = before_erasing {
        corrected.push((attempt, buffer.len()));
    }
    debug_assert_eq!(replay(trial), trial.typed);

    // The finished text first, so a gap that was never repaired is not also counted as corrected.
    let final_ops = compare(&target, &buffer, false, lenient);
    let skipped = skipped_words(&final_ops, &target);
    for op in &final_ops {
        let described = describe(*op, &target, &buffer, layout, &skipped);
        mistakes.extend(
            described.map(|m| Mistake { typed_word: typed_word(&final_ops, &target, &buffer, m.at), ..m }),
        );
    }
    for (attempt, kept) in corrected {
        let ops = compare(&target, &attempt, true, lenient);
        let skipped = skipped_words(&ops, &target);
        for &op in &ops {
            let end = match op {
                Op::Match { .. } => continue,
                Op::Swap { y, .. } => y + 2,
                Op::Wrong { y, .. } | Op::Extra { y, .. } | Op::Missed { y, .. } => y + 1,
            };
            if end <= kept {
                continue; // Still in the text, so it is judged later.
            }
            let Some(mistake) = describe(op, &target, &attempt, layout, &skipped) else { continue };
            let reached = ops.iter().map(target_end).max().unwrap_or(0);
            let word_done = reached >= word_range(&target, mistake.at).1;
            let typed_word = word_done.then(|| typed_word(&ops, &target, &attempt, mistake.at)).flatten();
            let mistake = Mistake { corrected: true, typed_word, ..mistake };
            let gap_known = matches!(mistake.kind, MistakeKind::Missed | MistakeKind::SkippedWord)
                && mistakes.iter().any(|m| m.kind == mistake.kind && m.at == mistake.at);
            if !gap_known {
                mistakes.push(mistake);
            }
        }
    }
    mistakes.sort_by_key(|m| (m.at, m.corrected));

    let fixed_later = |t: usize| mistakes.iter().any(|m| m.corrected && m.letters().contains(&t));
    let timed_correct_keys =
        final_ops.iter().filter(|op| matches!(op, Op::Match { t, y } if *y > 0 && !fixed_later(*t))).count();

    let presses: Vec<_> = trial.keys.iter().filter(|k| k.down && !k.repeat && k.text.is_some()).collect();
    let cue_at =
        if trial.cue == Cue::Hear { trial.speech.iter().find(|s| s.started).map(|s| s.t) } else { Some(0) };
    let response_ms = presses.first().zip(cue_at).and_then(|(first, cue)| first.t.checked_sub(cue)).map(ms);
    // Only neighbouring key presses count: a gap that contains a Backspace is fixing, not typing.
    let downs: Vec<_> = trial.keys.iter().filter(|k| k.down && !k.repeat && !is_modifier(&k.code)).collect();
    let intervals = downs
        .windows(2)
        .filter(|w| w[0].text.is_some() && w[1].text.is_some())
        .map(|w| Interval {
            from: w[0].text.clone().unwrap_or_default(),
            to: w[1].text.clone().unwrap_or_default(),
            ms: ms(w[1].t.saturating_sub(w[0].t)),
        })
        .collect();
    let holds_ms = trial
        .keys
        .iter()
        .enumerate()
        .filter(|(_, k)| k.down && !k.repeat && k.text.is_some())
        .filter_map(|(i, press)| {
            let next = trial.keys[i + 1..].iter().find(|k| k.code == press.code && !k.repeat)?;
            (!next.down).then(|| ms(next.t.saturating_sub(press.t)))
        })
        .collect();
    let typing_ms = match (presses.first(), presses.last()) {
        (Some(a), Some(b)) => ms(b.t.saturating_sub(a.t)),
        _ => 0.0,
    };
    Analysis {
        mistakes,
        target_chars: target.len(),
        response_ms,
        intervals,
        holds_ms,
        typing_ms,
        typed_chars: buffer.len(),
        timed_correct_keys,
    }
}

fn ms(us: u64) -> f64 {
    us as f64 / 1000.0
}

fn is_modifier(code: &str) -> bool {
    ["Shift", "Control", "Alt", "Super", "Meta", "CapsLock"].iter().any(|m| code.starts_with(m))
}

fn replay(trial: &Trial) -> String {
    let mut typed = String::new();
    for key in trial.keys.iter().filter(|k| k.down) {
        apply(&mut typed, &key.code, key.text.as_deref());
    }
    typed
}

/// Aligns the text, with indexes into the unfiltered `typed`.
fn compare(target: &[char], typed: &[Typed], prefix: bool, lenient: bool) -> Vec<Op> {
    let mut end = typed.len();
    if !prefix {
        // A space after the last word is not a mistake.
        while end > 0 && typed[end - 1].c == ' ' {
            end -= 1;
        }
    }
    let kept: Vec<usize> = (0..end).filter(|&i| !(lenient && is_punctuation(typed[i].c))).collect();
    let fold = |c: char| if lenient { c.to_lowercase().next().unwrap_or(c) } else { c };
    let chars: Vec<char> = kept.iter().map(|&i| fold(typed[i].c)).collect();
    let target: Vec<char> = target.iter().map(|&c| fold(c)).collect();
    let real = |y: usize| kept.get(y).copied().unwrap_or(end);
    align(&target, &chars, prefix)
        .into_iter()
        .map(|op| match op {
            Op::Match { t, y } => Op::Match { t, y: real(y) },
            Op::Wrong { t, y } => Op::Wrong { t, y: real(y) },
            Op::Swap { t, y } => Op::Swap { t, y: real(y) },
            Op::Missed { t, y } => Op::Missed { t, y: real(y) },
            Op::Extra { t, y } => Op::Extra { t, y: real(y) },
        })
        .collect()
}

fn describe(
    op: Op,
    target: &[char],
    typed: &[Typed],
    layout: &Layout,
    skipped: &[(usize, usize)],
) -> Option<Mistake> {
    if let Op::Missed { t, .. } = op {
        if let Some(&(start, end)) = skipped.iter().find(|(start, end)| (*start..*end).contains(&t)) {
            // One mistake for the word, reported at its first letter.
            return (t == start).then(|| {
                let word: String = target[start..end].iter().collect();
                Mistake {
                    kind: MistakeKind::SkippedWord,
                    expected: word.clone(),
                    typed: String::new(),
                    word,
                    position: 0,
                    typed_word: None,
                    offset: None,
                    corrected: false,
                    at: start,
                }
            });
        }
        if target[t] == ' ' && skipped.iter().any(|(start, end)| t + 1 == *start || t == *end) {
            return None; // The space went with the word.
        }
    }

    let (kind, at, expected, got, offset) = match op {
        Op::Match { .. } => return None,
        Op::Swap { t, .. } => {
            let pair = [target[t], target[t + 1]];
            let reversed: String = pair.iter().rev().collect();
            (MistakeKind::Swapped, t, pair.iter().collect(), reversed, None)
        }
        Op::Wrong { t, y } => {
            let (want, got) = (target[t], &typed[y]);
            let same_letter = want.to_lowercase().eq(got.c.to_lowercase());
            let kind = if same_letter { MistakeKind::WrongCase } else { MistakeKind::Wrong };
            let offset = layout
                .key_for(want)
                .and_then(|(code, _)| key_position(code))
                .zip(key_position(&got.code))
                .map(|(want, got)| (got.0 - want.0, got.1 - want.1));
            (kind, t, want.to_string(), got.c.to_string(), offset)
        }
        Op::Missed { t, .. } => (MistakeKind::Missed, t, target[t].to_string(), String::new(), None),
        Op::Extra { t, y } => {
            let twice = y > 0 && typed[y - 1].c == typed[y].c;
            let kind = if twice { MistakeKind::Doubled } else { MistakeKind::Extra };
            (kind, t, String::new(), typed[y].c.to_string(), None)
        }
    };
    let (word, position) = word_at(target, at);
    Some(Mistake {
        kind,
        expected,
        typed: got,
        word,
        position,
        typed_word: None,
        offset,
        corrected: false,
        at,
    })
}

/// The word around a target index. An index on a space belongs to the word before it.
fn word_range(target: &[char], at: usize) -> (usize, usize) {
    let at = at.min(target.len());
    let start = target[..at].iter().rposition(|c| *c == ' ').map_or(0, |i| i + 1);
    let end = target[at..].iter().position(|c| *c == ' ').map_or(target.len(), |i| at + i);
    (start, end)
}

fn word_at(target: &[char], at: usize) -> (String, usize) {
    let (start, end) = word_range(target, at);
    (target[start..end].iter().collect(), at - start)
}

/// Words of which not one letter was typed.
fn skipped_words(ops: &[Op], target: &[char]) -> Vec<(usize, usize)> {
    let mut missed = vec![false; target.len()];
    for op in ops {
        if let Op::Missed { t, .. } = op {
            missed[*t] = true;
        }
    }
    let mut words = Vec::new();
    let mut start = 0;
    for word in target.split(|c| *c == ' ') {
        let end = start + word.len();
        if !word.is_empty() && missed[start..end].iter().all(|m| *m) {
            words.push((start, end));
        }
        start = end + 1;
    }
    words
}

fn target_end(op: &Op) -> usize {
    match *op {
        Op::Match { t, .. } | Op::Wrong { t, .. } | Op::Missed { t, .. } => t + 1,
        Op::Swap { t, .. } => t + 2,
        Op::Extra { t, .. } => t,
    }
}

/// What was typed in place of the word at a target index.
fn typed_word(ops: &[Op], target: &[char], typed: &[Typed], at: usize) -> Option<String> {
    let range = word_range(target, at);
    let mut word = String::new();
    for op in ops {
        let (t, y, count) = match *op {
            Op::Match { t, y } | Op::Wrong { t, y } | Op::Extra { t, y } => (t, y, 1),
            Op::Swap { t, y } => (t, y, 2),
            Op::Missed { .. } => continue,
        };
        if word_range(target, t) == range {
            word.extend(typed[y..y + count].iter().map(|k| k.c));
        }
    }
    let word = word.trim();
    (!word.is_empty()).then(|| word.to_owned())
}

impl Mistake {
    /// The letters of the line that it got wrong. None for an extra letter.
    fn letters(&self) -> std::ops::Range<usize> {
        self.at..self.at + self.expected.chars().count()
    }

    /// How many characters it got wrong, for accuracy.
    pub fn weight(&self) -> usize {
        if self.kind == MistakeKind::SkippedWord { self.expected.chars().count() } else { 1 }
    }
}
