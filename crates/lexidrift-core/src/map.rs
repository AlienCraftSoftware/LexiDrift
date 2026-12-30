//! The mistake map: which mistakes keep coming back, and what they seem to depend on.
//!
//! Every count comes with how often the mistake *could* have happened. Without that, common letters
//! would always look like problem letters. The map describes typing; it is not a diagnosis.

use crate::analyze::{Analysis, Mistake, MistakeKind};
use crate::layout::{Layout, is_left_hand, key_position};
use crate::record::{Cue, Source, Trial};
use crate::stats::{Summary, likely_rate, summarize};
use crate::text::is_punctuation;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// A pattern counts as repeating from this many times, in at least two rounds...
const REPEATS: usize = 3;
/// ...and when it probably happens at least this often. Everyone types z for e once in a while; four
/// times in 800 is noise, however long the practice goes on.
const REPEAT_RATE: f64 = 0.01;
/// Lines needed on each side before a comparison says anything.
const LINES_NEEDED: usize = 10;
/// Fewest lines on each side for one kind of text to join a comparison.
const LINES_PER_GROUP: usize = 5;
/// How many standard errors apart two sides must be. Strict, because several things are compared at once.
const CLEAR: f64 = 3.0;
/// Presses of a letter needed before calling it slow.
const PRESSES_NEEDED: usize = 8;

/// One finished line and when it was typed.
#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub session: u64,
    pub round: u32,
    pub trial: &'a Trial,
    pub analysis: &'a Analysis,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MistakeMap {
    pub layout: String,
    pub lines: usize,
    pub sessions: Vec<SessionSummary>,
    /// First-try accuracy of each session, in percent, summarised over the sessions.
    pub accuracy: Option<Summary>,
    /// Milliseconds between keys, over every key press.
    pub interval_ms: Option<Summary>,
    /// Most frequent first.
    pub patterns: Vec<Pattern>,
    pub words: Vec<WordPattern>,
    pub keys: Vec<KeyStat>,
    pub slow_letters: Vec<SlowLetter>,
    pub comparisons: Vec<Comparison>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SessionSummary {
    /// Milliseconds since 1970, UTC.
    pub started_ms: u64,
    pub lines: usize,
    pub accuracy: f64,
    pub interval_ms: Option<Summary>,
}

/// One kind of mistake with the same letters.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pattern {
    pub kind: MistakeKind,
    pub expected: String,
    pub typed: String,
    pub count: usize,
    /// How often the expected letters were asked for. For extra and doubled letters, how often that
    /// letter was asked for.
    pub tries: usize,
    /// The likely range of the true rate, 0 to 1.
    pub rate_low: f64,
    pub rate_high: f64,
    /// Noticed and erased by the user.
    pub corrected: usize,
    pub rounds: usize,
    pub repeating: bool,
    pub clues: Vec<Clue>,
}

/// Something that could explain why these two letters get mixed up. More than one can be true.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Clue {
    NextKey,
    /// The same finger of the other hand.
    MirrorFinger,
    LooksAlike,
    SoundsAlike,
}

/// A word and one way it was mistyped: `the` as `teh`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WordPattern {
    pub word: String,
    pub typed: String,
    pub count: usize,
    pub tries: usize,
    pub rate_low: f64,
    pub rate_high: f64,
    pub rounds: usize,
    pub repeating: bool,
}

/// How often the letter on a key went wrong, and which keys were pressed instead.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KeyStat {
    pub code: String,
    pub tries: usize,
    pub mistakes: usize,
    pub pressed_instead: Vec<(String, usize)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SlowLetter {
    pub letter: String,
    pub median_ms: f64,
    /// 1.5 means half as long again as the usual gap.
    pub times_usual: f64,
    pub presses: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparison {
    pub about: &'static str,
    pub first: Side,
    pub second: Side,
    pub verdict: Verdict,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Side {
    pub name: &'static str,
    pub lines: usize,
    /// Mistakes per 100 letters.
    pub rate: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    NotEnoughYet,
    NoClearDifference,
    FirstIsHarder,
    SecondIsHarder,
}

#[derive(Default)]
struct Tally {
    count: usize,
    corrected: usize,
    rounds: BTreeSet<(u64, u32)>,
}

impl Tally {
    fn add(&mut self, entry: &Entry, corrected: bool) {
        self.count += 1;
        self.corrected += usize::from(corrected);
        self.rounds.insert((entry.session, entry.round));
    }

    fn repeating(&self, rate_low: f64) -> bool {
        self.count >= REPEATS && self.rounds.len() > 1 && rate_low >= REPEAT_RATE
    }
}

/// Builds the map for one keyboard. Entries from other keyboards are left out.
pub fn build(entries: &[Entry], layout: &Layout) -> MistakeMap {
    let entries: Vec<Entry> = entries.iter().filter(|e| e.trial.layout == layout.id).copied().collect();
    let sessions = sessions(&entries);
    let accuracy: Vec<f64> = sessions.iter().map(|s| s.accuracy).collect();
    let gaps: Vec<f64> = entries.iter().flat_map(|e| e.analysis.intervals_ms()).collect();
    MistakeMap {
        layout: layout.id.clone(),
        lines: entries.len(),
        accuracy: summarize(&accuracy),
        interval_ms: summarize(&gaps),
        patterns: patterns(&entries, layout),
        words: words(&entries),
        keys: keys(&entries, layout),
        slow_letters: slow_letters(&entries),
        comparisons: comparisons(&entries, layout),
        sessions,
    }
}

fn sessions(entries: &[Entry]) -> Vec<SessionSummary> {
    let mut groups: BTreeMap<u64, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        groups.entry(entry.session).or_default().push(entry);
    }
    groups
        .into_iter()
        .map(|(started_ms, group)| {
            let chars: usize = group.iter().map(|e| e.analysis.target_chars).sum();
            let wrong: usize = group.iter().flat_map(|e| &e.analysis.mistakes).map(Mistake::weight).sum();
            let gaps: Vec<f64> = group.iter().flat_map(|e| e.analysis.intervals_ms()).collect();
            SessionSummary {
                started_ms,
                lines: group.len(),
                accuracy: (1.0 - wrong as f64 / chars.max(1) as f64).max(0.0) * 100.0,
                interval_ms: summarize(&gaps),
            }
        })
        .collect()
}

pub(crate) fn patterns(entries: &[Entry], layout: &Layout) -> Vec<Pattern> {
    let mut asked: BTreeMap<String, usize> = BTreeMap::new();
    let mut found: BTreeMap<(MistakeKind, String, String), Tally> = BTreeMap::new();
    for entry in entries {
        let target: Vec<char> = entry.trial.target.to_lowercase().chars().collect();
        for (i, c) in target.iter().enumerate() {
            *asked.entry(c.to_string()).or_default() += 1;
            if let Some(next) = target.get(i + 1) {
                *asked.entry(format!("{c}{next}")).or_default() += 1;
            }
        }
        for m in entry.analysis.mistakes.iter().filter(|m| m.kind != MistakeKind::SkippedWord) {
            let key = (m.kind, m.expected.to_lowercase(), m.typed.to_lowercase());
            found.entry(key).or_default().add(entry, m.corrected);
        }
    }
    let mut patterns: Vec<Pattern> = found
        .into_iter()
        .map(|((kind, expected, typed), tally)| {
            let tries = match kind {
                MistakeKind::Extra | MistakeKind::Doubled => asked.get(&typed).copied().unwrap_or(0),
                _ => asked.get(&expected).copied().unwrap_or(0),
            };
            let (rate_low, rate_high) = likely_rate(tally.count, tries);
            let clues =
                if kind == MistakeKind::Wrong { clues(&expected, &typed, layout) } else { Vec::new() };
            Pattern {
                kind,
                expected,
                typed,
                count: tally.count,
                tries,
                rate_low,
                rate_high,
                corrected: tally.corrected,
                rounds: tally.rounds.len(),
                repeating: tally.repeating(rate_low),
                clues,
            }
        })
        .collect();
    patterns.sort_by(|a, b| {
        (b.repeating, b.count).cmp(&(a.repeating, a.count)).then(b.rate_low.total_cmp(&a.rate_low))
    });
    patterns
}

fn clues(expected: &str, typed: &str, layout: &Layout) -> Vec<Clue> {
    let (Some(a), Some(b)) = (expected.chars().next(), typed.chars().next()) else { return Vec::new() };
    let mut clues = Vec::new();
    let place = |c| layout.key_for(c).and_then(|(code, _)| key_position(code));
    if let (Some(a), Some(b)) = (place(a), place(b)) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        if dx.hypot(dy) < 1.3 {
            clues.push(Clue::NextKey);
        }
        // F and J, D and K: the same row, and the same distance from the middle of the hands.
        const ROW_START: [f32; 4] = [0.0, 1.5, 1.75, 2.25];
        let column = |(x, y): (f32, f32)| ROW_START.get(y as usize).map(|start| x - start);
        if let (Some(ca), Some(cb)) = (column(a), column(b))
            && dy == 0.0
            && a.1 > 0.0
            && ca + cb == 9.0
        {
            clues.push(Clue::MirrorFinger);
        }
    }
    let together = |groups: &[&str]| groups.iter().any(|g| g.contains(a) && g.contains(b));
    let (looks, sounds): (&[&str], &[&str]) = match layout.lang.as_str() {
        "en" => (
            &["bdpq", "mwn", "nu", "nhr", "il1", "it", "vy", "ceo", "gq"],
            &["ck", "cs", "sz", "gj", "fv", "dt", "bp", "ae", "ei", "iy", "ou", "ao", "kq", "mn"],
        ),
        "ar" => (
            &["بتثني", "جحخ", "دذ", "رز", "سش", "صض", "طظ", "عغ", "فق", "وؤر", "ىيئ", "اأإآ", "هة"],
            &["سصث", "تط", "دض", "ذظز", "كق", "هحة", "اعء", "أإآاء", "غخ", "ىا"],
        ),
        _ => (&[], &[]),
    };
    if together(looks) {
        clues.push(Clue::LooksAlike);
    }
    if together(sounds) {
        clues.push(Clue::SoundsAlike);
    }
    clues
}

/// Lowercase, without the punctuation around it, so `The`, `the` and `the.` are one word.
pub(crate) fn plain_word(word: &str) -> String {
    word.trim_matches(is_punctuation).to_lowercase()
}

/// Each word that was finished wrong in this line: the word, how it was typed, and whether the user fixed it.
/// Two mistakes in one word are one wrong word.
pub(crate) fn attempts(entry: &Entry) -> Vec<(String, String, bool)> {
    let mut seen = BTreeSet::new();
    let mut attempts = Vec::new();
    for m in &entry.analysis.mistakes {
        let Some(typed) = &m.typed_word else { continue };
        let (word, typed) = (plain_word(&m.word), plain_word(typed));
        if word != typed && !typed.is_empty() && seen.insert((m.at - m.position, typed.clone())) {
            attempts.push((word, typed, m.corrected));
        }
    }
    attempts
}

pub(crate) fn words(entries: &[Entry]) -> Vec<WordPattern> {
    let mut asked: BTreeMap<String, usize> = BTreeMap::new();
    let mut found: BTreeMap<(String, String), Tally> = BTreeMap::new();
    for entry in entries.iter().filter(|e| e.trial.source != Source::Letters) {
        for word in entry.trial.target.split(' ') {
            *asked.entry(plain_word(word)).or_default() += 1;
        }
        for (word, typed, corrected) in attempts(entry) {
            found.entry((word, typed)).or_default().add(entry, corrected);
        }
    }
    let mut words: Vec<WordPattern> = found
        .into_iter()
        .map(|((word, typed), tally)| {
            let tries = asked.get(&word).copied().unwrap_or(0);
            let (rate_low, rate_high) = likely_rate(tally.count, tries);
            let (count, rounds, repeating) = (tally.count, tally.rounds.len(), tally.repeating(rate_low));
            WordPattern { word, typed, count, tries, rate_low, rate_high, rounds, repeating }
        })
        .collect();
    words.sort_by(|a, b| {
        (b.repeating, b.count).cmp(&(a.repeating, a.count)).then(b.rate_low.total_cmp(&a.rate_low))
    });
    words
}

fn keys(entries: &[Entry], layout: &Layout) -> Vec<KeyStat> {
    let mut stats: BTreeMap<&str, (usize, usize, BTreeMap<String, usize>)> = BTreeMap::new();
    for entry in entries {
        for c in entry.trial.target.chars() {
            if let Some((code, _)) = layout.key_for(c) {
                stats.entry(code).or_default().0 += 1;
            }
        }
        for m in &entry.analysis.mistakes {
            if matches!(m.kind, MistakeKind::Extra | MistakeKind::Doubled | MistakeKind::SkippedWord) {
                continue;
            }
            let key = |text: &str| text.chars().next().and_then(|c| layout.key_for(c)).map(|(code, _)| code);
            let Some(code) = key(&m.expected) else { continue };
            let stat = stats.entry(code).or_default();
            stat.1 += 1;
            if m.kind == MistakeKind::Wrong
                && let Some(pressed) = key(&m.typed)
            {
                *stat.2.entry(pressed.to_owned()).or_default() += 1;
            }
        }
    }
    stats
        .into_iter()
        .map(|(code, (tries, mistakes, instead))| {
            let mut pressed_instead: Vec<_> = instead.into_iter().collect();
            pressed_instead.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
            KeyStat { code: code.to_owned(), tries, mistakes, pressed_instead }
        })
        .collect()
}

fn slow_letters(entries: &[Entry]) -> Vec<SlowLetter> {
    let mut by_letter: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut all = Vec::new();
    for i in entries.iter().flat_map(|e| &e.analysis.intervals) {
        // The first letter of a word is always slower, for everyone.
        if i.from != " " && i.to.chars().all(char::is_alphabetic) {
            by_letter.entry(i.to.to_lowercase()).or_default().push(i.ms);
            all.push(i.ms);
        }
    }
    let Some(usual) = summarize(&all).map(|s| s.median).filter(|m| *m > 0.0) else { return Vec::new() };
    let mut slow: Vec<SlowLetter> = by_letter
        .into_iter()
        .filter(|(_, gaps)| gaps.len() >= PRESSES_NEEDED)
        .filter_map(|(letter, gaps)| {
            let median_ms = summarize(&gaps)?.median;
            let times_usual = median_ms / usual;
            (times_usual >= 1.25).then_some(SlowLetter {
                letter,
                median_ms,
                times_usual,
                presses: gaps.len(),
            })
        })
        .collect();
    slow.sort_by(|a, b| b.times_usual.total_cmp(&a.times_usual));
    slow
}

/// Letters asked for and mistakes on them, leaving out what a listener cannot hear.
fn letter_rate(entry: &Entry, counts: impl Fn(MistakeKind) -> bool) -> f64 {
    let letters = entry.trial.target.chars().filter(|c| c.is_alphanumeric()).count();
    let is_letter = |m: &&Mistake| m.expected.chars().chain(m.typed.chars()).any(char::is_alphanumeric);
    let wrong: usize = entry
        .analysis
        .mistakes
        .iter()
        .filter(|m| m.kind != MistakeKind::WrongCase && counts(m.kind))
        .filter(is_letter)
        .map(Mistake::weight)
        .sum();
    100.0 * wrong as f64 / letters.max(1) as f64
}

fn comparisons(entries: &[Entry], layout: &Layout) -> Vec<Comparison> {
    use MistakeKind::{Missed, SkippedWord, Wrong};
    let cue = |e: &Entry| match e.trial.cue {
        Cue::Hear => Some(true),
        Cue::See => Some(false),
        Cue::Both => None,
    };
    let source = |e: &Entry| e.trial.source as u8;
    let any = |_| true;
    let random = |e: &Entry| Some(e.trial.source == Source::Letters);
    let by_cue = |e: &Entry| e.trial.cue as u8;
    let left = |e: &Entry, at: usize| {
        let c = e.trial.target.chars().nth(at)?;
        layout.key_for(c).and_then(|(code, _)| is_left_hand(code))
    };
    // The place inside words of three letters or more: 0 first, 1 middle, 2 last.
    let place = |e: &Entry, at: usize| {
        if e.trial.source == Source::Letters {
            return None;
        }
        let target: Vec<char> = e.trial.target.chars().collect();
        let letter = |i: usize| target.get(i).is_some_and(|c| c.is_alphanumeric() || *c == '\'');
        let (before, after) = (at > 0 && letter(at - 1), letter(at + 1));
        let long = at > 1 && before && letter(at - 2) || before && after || after && letter(at + 2);
        (letter(at) && long).then_some(match (before, after) {
            (false, _) => 0,
            (true, true) => 1,
            (true, false) => 2,
        })
    };
    let first = |e: &Entry, at: usize| place(e, at).filter(|p| *p != 2).map(|p| p == 0);
    let last = |e: &Entry, at: usize| place(e, at).filter(|p| *p != 0).map(|p| p == 2);
    vec![
        between(entries, "All mistakes", ["hearing", "seeing"], cue, source, any),
        between(entries, "Wrong letters", ["hearing", "seeing"], cue, source, |k| k == Wrong),
        between(entries, "Missed letters", ["hearing", "seeing"], cue, source, |k| {
            matches!(k, Missed | SkippedWord)
        }),
        between(entries, "All mistakes", ["random letters", "real words"], random, by_cue, any),
        within(entries, "Place in the word", ["first letter", "middle letters"], first),
        within(entries, "Place in the word", ["last letter", "middle letters"], last),
        within(entries, "Side of the keyboard", ["left hand", "right hand"], left),
    ]
}

/// Compares two sets of lines. Lines are only compared with lines of the same `group`, so that
/// practising more words by ear, for example, does not pass for a difference between ear and eye.
fn between(
    entries: &[Entry],
    about: &'static str,
    names: [&'static str; 2],
    side: impl Fn(&Entry) -> Option<bool>,
    group: impl Fn(&Entry) -> u8,
    counts: impl Fn(MistakeKind) -> bool,
) -> Comparison {
    let mut groups: BTreeMap<u8, [Vec<f64>; 2]> = BTreeMap::new();
    let mut lines = [0, 0];
    for entry in entries {
        if let Some(is_first) = side(entry) {
            let rate = letter_rate(entry, &counts);
            groups.entry(group(entry)).or_default()[usize::from(!is_first)].push(rate);
            lines[usize::from(!is_first)] += 1;
        }
    }
    let usable: Vec<[Summary; 2]> = groups
        .values()
        .filter(|sides| sides.iter().all(|s| s.len() >= LINES_PER_GROUP))
        .filter_map(|[a, b]| Some([summarize(a)?, summarize(b)?]))
        .collect();
    let used = |i: usize| usable.iter().map(|g| g[i].count).sum::<usize>();
    let mean = |i: usize| usable.iter().map(|g| g[i].mean).sum::<f64>() / usable.len().max(1) as f64;
    let variance = usable.iter().flatten().map(|s| s.variance / s.count as f64).sum::<f64>();
    let error = variance.sqrt() / usable.len().max(1) as f64;
    let enough = used(0) >= LINES_NEEDED && used(1) >= LINES_NEEDED;
    let rates = [mean(0), mean(1)];
    comparison(about, names, lines, rates, rates[0] - rates[1], error, enough)
}

/// Compares two kinds of letters inside the same lines.
fn within(
    entries: &[Entry],
    about: &'static str,
    names: [&'static str; 2],
    side: impl Fn(&Entry, usize) -> Option<bool>,
) -> Comparison {
    let mut rates = [Vec::new(), Vec::new()];
    for entry in entries {
        let (mut asked, mut wrong) = ([0usize; 2], [0usize; 2]);
        for at in 0..entry.trial.target.chars().count() {
            if let Some(is_first) = side(entry, at) {
                asked[usize::from(!is_first)] += 1;
            }
        }
        for m in &entry.analysis.mistakes {
            if matches!(m.kind, MistakeKind::Wrong | MistakeKind::Missed | MistakeKind::Swapped)
                && let Some(is_first) = side(entry, m.at)
            {
                wrong[usize::from(!is_first)] += 1;
            }
        }
        if asked[0] > 0 && asked[1] > 0 {
            for i in 0..2 {
                rates[i].push(100.0 * wrong[i] as f64 / asked[i] as f64);
            }
        }
    }
    let lines = rates[0].len();
    let differences: Vec<f64> = rates[0].iter().zip(&rates[1]).map(|(a, b)| a - b).collect();
    let mean = |values: &[f64]| summarize(values).map_or(0.0, |s| s.mean);
    let error = summarize(&differences).map_or(0.0, |s| (s.variance / s.count as f64).sqrt());
    let sides = [mean(&rates[0]), mean(&rates[1])];
    comparison(about, names, [lines, lines], sides, mean(&differences), error, lines >= 2 * LINES_NEEDED)
}

fn comparison(
    about: &'static str,
    names: [&'static str; 2],
    lines: [usize; 2],
    rates: [f64; 2],
    difference: f64,
    error: f64,
    enough: bool,
) -> Comparison {
    let verdict = if !enough {
        Verdict::NotEnoughYet
    } else if difference.abs() <= CLEAR * error || error == 0.0 {
        Verdict::NoClearDifference
    } else if difference > 0.0 {
        Verdict::FirstIsHarder
    } else {
        Verdict::SecondIsHarder
    };
    let side = |i: usize| Side { name: names[i], lines: lines[i], rate: rates[i] };
    Comparison { about, first: side(0), second: side(1), verdict }
}

/// The same wrong key pressed for the same right key on more than one keyboard. The letters differ
/// there, so what repeats is the place under the finger.
pub fn shared_key_mistakes(maps: &[MistakeMap]) -> Vec<(String, String)> {
    let mut seen: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for map in maps {
        for key in &map.keys {
            for (pressed, count) in &key.pressed_instead {
                if *count >= REPEATS {
                    *seen.entry((&key.code, pressed)).or_default() += 1;
                }
            }
        }
    }
    seen.into_iter()
        .filter(|(_, keyboards)| *keyboards > 1)
        .map(|((right, pressed), _)| (right.to_owned(), pressed.to_owned()))
        .collect()
}

/// The map as a knowledge graph: letters, words and keys joined by what happened between them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Graph {
    pub nodes: BTreeSet<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Node {
    pub id: String,
    pub kind: &'static str,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub relation: &'static str,
    pub count: usize,
    pub tries: usize,
    pub rate_low: f64,
    pub rate_high: f64,
    pub repeating: bool,
    pub clues: Vec<Clue>,
}

pub fn graph(map: &MistakeMap, layout: &Layout) -> Graph {
    let mut nodes = BTreeSet::new();
    let mut edges = Vec::new();
    let mut node = |kind: &'static str, label: &str| {
        let id = format!("{}/{kind}/{label}", map.layout);
        nodes.insert(Node { id: id.clone(), kind, label: label.to_owned() });
        id
    };
    for p in &map.patterns {
        let (from, to, relation) = match p.kind {
            MistakeKind::Wrong => (node("letter", &p.expected), node("letter", &p.typed), "typed_as"),
            MistakeKind::Swapped => (node("pair", &p.expected), node("pair", &p.typed), "swapped_to"),
            MistakeKind::Missed => (node("letter", &p.expected), node("event", "missed"), "was"),
            MistakeKind::WrongCase => (node("letter", &p.expected), node("event", "wrong capital"), "was"),
            MistakeKind::Extra => (node("letter", &p.typed), node("event", "extra"), "was"),
            MistakeKind::Doubled => (node("letter", &p.typed), node("event", "doubled"), "was"),
            MistakeKind::SkippedWord => continue,
        };
        edges.push(Edge {
            from,
            to,
            relation,
            count: p.count,
            tries: p.tries,
            rate_low: p.rate_low,
            rate_high: p.rate_high,
            repeating: p.repeating,
            clues: p.clues.clone(),
        });
    }
    for w in &map.words {
        edges.push(Edge {
            from: node("word", &w.word),
            to: node("word", &w.typed),
            relation: "typed_as",
            count: w.count,
            tries: w.tries,
            rate_low: w.rate_low,
            rate_high: w.rate_high,
            repeating: w.repeating,
            clues: Vec::new(),
        });
    }
    for key in map.keys.iter().filter(|k| k.mistakes > 0) {
        let Some((_, letter)) = layout.keys().find(|(code, _)| *code == key.code) else { continue };
        let (rate_low, rate_high) = likely_rate(key.mistakes, key.tries);
        edges.push(Edge {
            from: node("letter", letter),
            to: node("key", &key.code),
            relation: "is_on",
            count: key.mistakes,
            tries: key.tries,
            rate_low,
            rate_high,
            repeating: key.mistakes >= REPEATS && rate_low >= REPEAT_RATE,
            clues: Vec::new(),
        });
    }
    Graph { nodes, edges }
}
