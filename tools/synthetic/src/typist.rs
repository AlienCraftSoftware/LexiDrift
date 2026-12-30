//! Made-up people. Each has words they usually get wrong, always in the same way, and now and then a slip.

use lexidrift_core::layout::{Layout, key_position};
use lexidrift_core::rng::Rng;
use std::collections::BTreeMap;

/// Shorter words are only ever mixed up with another word.
const SHORTEST: usize = 3;
/// How many of the words are hard for a person.
const HARD_WORDS: f64 = 0.2;
/// How often a hard word goes wrong.
const HARD_WORD_FAILS: f64 = 0.7;
/// How often any other word goes wrong.
const SLIPS: f64 = 0.015;
/// How far apart neighbouring keys are, in key widths.
const NEAR: f32 = 1.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Swapped,
    NearKey,
    Missed,
    Doubled,
    LookAlike,
    SoundAlike,
    /// Another real word: only the sentence shows that it is wrong.
    MixedUp,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Swapped => "swapped",
            Self::NearKey => "near_key",
            Self::Missed => "missed",
            Self::Doubled => "doubled",
            Self::LookAlike => "look_alike",
            Self::SoundAlike => "sound_alike",
            Self::MixedUp => "mixed_up",
        }
    }
}

pub struct Person {
    pub name: &'static str,
    /// What goes wrong most. Listed twice means twice as often.
    pub kinds: &'static [Kind],
}

pub const PEOPLE: [Person; 6] = [
    Person { name: "fast_fingers", kinds: &[Kind::NearKey, Kind::NearKey, Kind::Doubled] },
    Person { name: "swaps", kinds: &[Kind::Swapped, Kind::Swapped, Kind::Swapped, Kind::Missed] },
    Person { name: "leaves_out", kinds: &[Kind::Missed, Kind::Missed, Kind::Missed, Kind::Swapped] },
    Person { name: "look_alikes", kinds: &[Kind::LookAlike, Kind::LookAlike, Kind::Swapped] },
    Person { name: "sound_alikes", kinds: &[Kind::SoundAlike, Kind::SoundAlike, Kind::Missed] },
    Person { name: "mixes_words", kinds: &[Kind::MixedUp, Kind::MixedUp, Kind::Swapped] },
];

pub struct Language {
    pub layout: Layout,
    /// A real word, and the one it is mixed up with.
    pub mixed_up: BTreeMap<String, String>,
}

const LOOK_ALIKES: [&str; 12] = [
    "bd",
    "db",
    "pq",
    "qp",
    "nu",
    "un",
    "mw",
    "wm",
    "\u{62d}\u{62e}",
    "\u{62e}\u{62d}",
    "\u{628}\u{62a}",
    "\u{62a}\u{628}",
];

const SOUND_ALIKES: [(&str, &str); 18] = [
    ("ie", "ei"),
    ("ei", "ie"),
    ("ph", "f"),
    ("ck", "k"),
    ("ea", "ee"),
    ("ee", "ea"),
    ("ou", "ow"),
    ("ai", "ay"),
    ("er", "ur"),
    ("wh", "w"),
    ("kn", "n"),
    ("ght", "t"),
    ("\u{629}", "\u{647}"),
    ("\u{623}", "\u{627}"),
    ("\u{636}", "\u{638}"),
    ("\u{638}", "\u{636}"),
    ("\u{649}", "\u{64a}"),
    ("\u{635}", "\u{633}"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    pub typed: String,
    pub meant: String,
    pub kind: Kind,
    /// This person usually types this word so.
    pub habit: bool,
}

/// How this person types a sentence. It always keeps its words and spaces.
pub fn types(person: &Person, language: &Language, sentence: &str, rng: &mut Rng) -> (String, Vec<Mistake>) {
    let mut mistakes = Vec::new();
    let typed: Vec<String> = sentence
        .split(' ')
        .map(|piece| {
            let word = piece.trim_matches(|c: char| !c.is_alphabetic());
            let Some((typed, kind, habit)) = mistyped(person, language, &word.to_lowercase(), rng) else {
                return piece.to_owned();
            };
            let typed = if word.starts_with(char::is_uppercase) { capitalized(&typed) } else { typed };
            mistakes.push(Mistake { typed: typed.clone(), meant: word.to_owned(), kind, habit });
            piece.replacen(word, &typed, 1)
        })
        .collect();
    (typed.join(" "), mistakes)
}

fn mistyped(person: &Person, language: &Language, word: &str, rng: &mut Rng) -> Option<(String, Kind, bool)> {
    // Only the person and the word decide, so a hard word goes wrong the same way each time.
    let mut own = Rng::new(seed(&[person.name, word]));
    let mixes = person.kinds.contains(&Kind::MixedUp) && language.mixed_up.contains_key(word);
    if (mixes || own.chance(HARD_WORDS)) && rng.chance(HARD_WORD_FAILS) {
        let kind = if mixes { Kind::MixedUp } else { *own.pick(person.kinds) };
        if let Some(typed) = change(kind, language, word, &mut own) {
            return Some((typed, kind, true));
        }
    }
    if rng.chance(SLIPS) {
        let kind = *rng.pick(&[Kind::NearKey, Kind::Swapped, Kind::Missed, Kind::Doubled]);
        return Some((change(kind, language, word, rng)?, kind, false));
    }
    None
}

/// `None` when this kind of mistake cannot happen in this word.
fn change(kind: Kind, language: &Language, word: &str, rng: &mut Rng) -> Option<String> {
    if kind == Kind::MixedUp {
        return language.mixed_up.get(word).cloned();
    }
    let letters: Vec<char> = word.chars().collect();
    if letters.len() < SHORTEST || !letters.iter().all(|c| c.is_alphabetic()) {
        return None;
    }
    let with = |from: usize, to: usize, new: &str| -> String {
        letters[..from].iter().copied().chain(new.chars()).chain(letters[to..].iter().copied()).collect()
    };
    // People rarely get the first letter wrong.
    let ways: Vec<String> = match kind {
        Kind::Swapped => (1..letters.len() - 1)
            .map(|i| with(i, i + 2, &format!("{}{}", letters[i + 1], letters[i])))
            .collect(),
        Kind::Missed => (1..letters.len()).map(|i| with(i, i + 1, "")).collect(),
        Kind::Doubled => (1..letters.len()).map(|i| with(i, i, &letters[i].to_string())).collect(),
        Kind::NearKey => (1..letters.len())
            .flat_map(|i| near(&language.layout, letters[i]).into_iter().map(move |c| (i, c)))
            .map(|(i, c)| with(i, i + 1, &c.to_string()))
            .collect(),
        Kind::LookAlike => (0..letters.len())
            .flat_map(|i| LOOK_ALIKES.iter().map(move |pair| (i, pair)))
            .filter(|(i, pair)| pair.starts_with(letters[*i]))
            .map(|(i, pair)| with(i, i + 1, &pair.chars().skip(1).collect::<String>()))
            .collect(),
        Kind::SoundAlike => SOUND_ALIKES
            .iter()
            .filter(|(right, _)| word.contains(right))
            .map(|(right, wrong)| word.replacen(right, wrong, 1))
            .collect(),
        Kind::MixedUp => vec![],
    };
    let ways: Vec<String> = ways.into_iter().filter(|way| way != word).collect();
    (!ways.is_empty()).then(|| rng.pick(&ways).clone())
}

fn near(layout: &Layout, letter: char) -> Vec<char> {
    let Some(at) = layout.key_for(letter).and_then(|(code, _)| key_position(code)) else { return vec![] };
    layout
        .letters()
        .into_iter()
        .filter(|c| *c != letter)
        .filter(|c| {
            let other = layout.key_for(*c).and_then(|(code, _)| key_position(code));
            other.is_some_and(|other| (at.0 - other.0).hypot(at.1 - other.1) < NEAR)
        })
        .collect()
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// FNV-1a: the same on every computer.
pub fn seed(parts: &[&str]) -> u64 {
    let bytes = parts.iter().flat_map(|part| part.bytes().chain([0]));
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, b| (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
