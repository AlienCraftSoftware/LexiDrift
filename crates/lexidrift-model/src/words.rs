//! The words that may have been meant, and how far each is from what was typed. The same as
//! `ML/lexidrift_ml/words.py`.

use std::collections::{BTreeSet, HashMap};

const LONGEST: usize = 24;
pub const FEATURES: usize = 9;
const MIXED_UP: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../ML/mixed-up.txt"));

struct Word {
    text: String,
    /// Its place in the word list of the model.
    id: usize,
    /// Which letters are in it, one bit each. Rules most words out at once.
    letters: u32,
    sorted: Vec<u8>,
}

/// Whole words, the most common first.
pub struct Words {
    all: Vec<Word>,
    rank: HashMap<String, usize>,
    /// Real words that people type for each other.
    mixed: HashMap<String, BTreeSet<String>>,
}

fn letters(word: &[u8]) -> u32 {
    word.iter().fold(0, |bits, b| bits | 1 << (b.to_ascii_lowercase().wrapping_sub(b'a') & 31))
}

fn sorted(word: &str) -> Vec<u8> {
    let mut letters = word.as_bytes().to_vec();
    letters.sort_unstable();
    letters
}

/// How many letters may be missing. Short words have too many neighbours.
fn reach(word: &str) -> usize {
    if word.len() < 5 { 1 } else { 2 }
}

impl Words {
    pub fn new(vocab: &[&str]) -> Self {
        let whole =
            |w: &str| w.bytes().all(|b| b.is_ascii_alphabetic()) && (w.len() > 1 || w == "a" || w == "i");
        let all: Vec<Word> = vocab
            .iter()
            .enumerate()
            .filter(|(_, w)| whole(w))
            .map(|(id, w)| Word {
                text: (*w).to_owned(),
                id,
                letters: letters(w.as_bytes()),
                sorted: sorted(w),
            })
            .collect();
        let rank = all.iter().enumerate().map(|(rank, word)| (word.text.clone(), rank)).collect();
        let mut mixed: HashMap<String, BTreeSet<String>> = HashMap::new();
        for line in MIXED_UP.lines().filter(|line| !line.starts_with('#')) {
            for word in line.split_whitespace() {
                mixed.entry(word.to_owned()).or_default().extend(line.split_whitespace().map(str::to_owned));
            }
        }
        Self { all, rank, mixed }
    }

    pub fn has(&self, word: &str) -> bool {
        self.rank.contains_key(word)
    }

    pub fn id(&self, word: &str) -> Option<usize> {
        self.rank.get(word).map(|rank| self.all[*rank].id)
    }

    /// What was typed always comes first: leaving a word alone is always a choice.
    pub fn candidates<'a>(&'a self, typed: &'a str, most: usize) -> Vec<&'a str> {
        if typed.len() > LONGEST {
            return vec![typed];
        }
        let (bits, order, far) = (letters(typed.as_bytes()), sorted(typed), reach(typed));
        let mixed = self.mixed.get(typed);
        let mut close: Vec<(f64, &str)> = Vec::new();
        for (rank, word) in self.all.iter().enumerate().filter(|(_, word)| word.text != typed) {
            let mixed = word.sorted == order || mixed.is_some_and(|mixed| mixed.contains(&word.text));
            if !mixed && !is_near(typed, bits, far, word) {
                continue;
            }
            let distance = distance(typed, &word.text).min(if mixed { 1.0 } else { 9.0 });
            close.push((distance + 0.12 * ((rank + 1) as f64).ln(), &word.text));
        }
        close.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
        [typed].into_iter().chain(close.into_iter().take(most - 1).map(|(_, word)| word)).collect()
    }

    /// How far `word` is from what was typed. `common`: how much a rare word counts as further away.
    pub fn distance(&self, typed: &str, word: &str, common: f64) -> f64 {
        let rank = self.rank.get(word).map_or(self.all.len(), |rank| *rank);
        distance(typed, word) + common * ((rank + 1) as f64).ln()
    }

    pub fn features(&self, typed: &str, word: &str) -> [f32; FEATURES] {
        let yes = |is: bool| f32::from(u8::from(is));
        let rank = self.rank.get(word);
        [
            yes(word == typed),
            yes(self.has(typed)),
            yes(word == typed && rank.is_none()),
            distance(typed, word) as f32,
            rank.map_or(1.2, |rank| (((rank + 1) as f64).ln() / 10.0) as f32),
            yes(typed.as_bytes().first() == word.as_bytes().first()),
            yes(sorted(typed) == sorted(word)),
            (word.len() as f32 - typed.len() as f32) / 3.0,
            typed.len().min(12) as f32 / 12.0,
        ]
    }
}

/// Whether both can be made equal by leaving out a letter or two on either side.
fn is_near(typed: &str, bits: u32, far: usize, word: &Word) -> bool {
    let (n, m, other) = (typed.len(), word.text.len(), reach(&word.text));
    let need = n.saturating_sub(far).max(m.saturating_sub(other));
    if need > n.min(m)
        || (bits & !word.letters).count_ones() as usize > far
        || (word.letters & !bits).count_ones() as usize > other
    {
        return false;
    }
    // The longest row of letters both have in the same order.
    let mut row = [0_u8; LONGEST + 3];
    for a in word.text.bytes() {
        let mut corner = 0;
        for (j, b) in typed.bytes().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if a == b { corner + 1 } else { above.max(row[j]) };
            corner = above;
        }
    }
    usize::from(row[n]) >= need
}

/// How many slips turn `word` into `typed`. Common slips count for less than one.
fn distance(typed: &str, word: &str) -> f64 {
    let (t, w) = (typed.as_bytes(), word.as_bytes());
    let mut rows: Vec<Vec<f64>> = vec![(0..=w.len()).map(|j| j as f64).collect()];
    for i in 1..=t.len() {
        let mut row = vec![i as f64];
        for j in 1..=w.len() {
            let same = t[i - 1] == w[j - 1];
            let change = if same {
                0.0
            } else if near(t[i - 1], w[j - 1]) {
                0.7
            } else {
                1.0
            };
            let extra = if i > 1 && t[i - 2] == t[i - 1] { 0.6 } else { 1.0 };
            let mut best = (rows[i - 1][j - 1] + change).min(rows[i - 1][j] + extra).min(row[j - 1] + 0.8);
            if i > 1 && j > 1 && !same && t[i - 1] == w[j - 2] && t[i - 2] == w[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 0.6);
            }
            row.push(best);
        }
        rows.push(row);
    }
    rows[t.len()][w.len()]
}

/// Next to each other on a QWERTY keyboard.
fn near(a: u8, b: u8) -> bool {
    let at = |key: u8| {
        let rows = [("qwertyuiop", 0.0), ("asdfghjkl", 0.25), ("zxcvbnm", 0.75)];
        rows.iter()
            .zip([0.0, 1.0, 2.0])
            .find_map(|((keys, shift), y)| Some((keys.bytes().position(|k| k == key)? as f64 + shift, y)))
    };
    let (Some(a), Some(b)) = (at(a), at(b)) else { return false };
    (a.0 - b.0).hypot(a.1 - b.1) < 1.2
}
