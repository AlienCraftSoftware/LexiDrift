//! The simple fixer: the closest common word, without looking at the sentence. No machine learning. The same as
//! the simple fixer in `ML/lexidrift_ml/fair.py`, which chose the two numbers.

use crate::words::Words;
use lexidrift_core::live::{Answer, Model, Question};
use std::sync::LazyLock;

/// How much it counts how common a word is.
pub(crate) const COMMON: f64 = 0.2001;
/// A word that is further away than this is not sure enough.
const FURTHEST: f64 = 2.883;
const CHOICES: usize = 12;

/// The word list has no words with an apostrophe, so it would make another word of `dont`.
const SHORT_FORMS: [&str; 33] = [
    "I'm",
    "I've",
    "aren't",
    "couldn't",
    "didn't",
    "doesn't",
    "don't",
    "hadn't",
    "hasn't",
    "haven't",
    "he's",
    "isn't",
    "mustn't",
    "needn't",
    "she's",
    "shouldn't",
    "that's",
    "there's",
    "they'd",
    "they'll",
    "they're",
    "they've",
    "wasn't",
    "we've",
    "weren't",
    "what's",
    "who's",
    "wouldn't",
    "you'd",
    "you'll",
    "you're",
    "you've",
    "let's",
];

struct Typos(Words);

/// Read when it is first needed, and then kept.
static SHARED: LazyLock<Typos> = LazyLock::new(|| {
    let vocab = include_str!(released!("vocab.txt"));
    Typos(Words::new(&vocab.lines().collect::<Vec<_>>()))
});

/// Knows English only. Reads the word list only for a word that may be a typo, so that it costs nothing until then.
pub struct CommonTypos;

impl Model for CommonTypos {
    fn fix(&self, question: &Question) -> Option<Answer> {
        let typed = question.typed.as_str();
        if question.lang != "en" || question.is_word || !typed.bytes().all(|b| b.is_ascii_lowercase()) {
            return None;
        }
        short_form(typed).map(str::to_owned).or_else(|| SHARED.closest(typed)).map(Answer::Change)
    }
}

/// `don't` for `dont`.
pub(crate) fn short_form(typed: &str) -> Option<&'static str> {
    SHORT_FORMS.into_iter().find(|form| form.to_lowercase().replace('\'', "") == typed)
}

impl Typos {
    fn closest(&self, typed: &str) -> Option<String> {
        if typed.is_empty() || self.0.has(typed) {
            return None;
        }
        let choices = self.0.candidates(typed, CHOICES);
        let far = |word: &str| self.0.distance(typed, word, COMMON);
        let (word, far) =
            choices.iter().skip(1).map(|word| (word, far(word))).min_by(|a, b| a.1.total_cmp(&b.1))?;
        (far < FURTHEST).then(|| (*word).to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(lang: &str, typed: &str, is_word: bool) -> Option<String> {
        let question = Question { lang: lang.into(), before: String::new(), typed: typed.into(), is_word };
        match CommonTypos.fix(&question)? {
            Answer::Change(word) => Some(word),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn fixes_common_typos_and_leaves_the_rest_alone() {
        for (typed, right) in [
            ("becuase", "because"),
            ("teh", "the"),
            ("recieve", "receive"),
            ("dont", "don't"),
            ("im", "I'm"),
            ("youre", "you're"),
        ] {
            assert_eq!(fix("en", typed, false).as_deref(), Some(right), "{typed}");
        }
        for typed in ["", "qzxqzx", "caf\u{e9}", "Teh", "x1", "house", "tommorow", &"a".repeat(80)] {
            assert_eq!(fix("en", typed, false), None, "{typed}");
        }
        assert_eq!(fix("en", "teh", true), None, "the computer knows it");
        assert_eq!(fix("de", "teh", false), None);
    }
}
