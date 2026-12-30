//! Runs the small model that chooses the word someone meant. `ML` trains it and puts it in `ML/model/released`;
//! that one is built in. Nothing here reads the keyboard or writes a file.
//!
//! The words to choose from, their features and the scores have to be the same as in `ML/lexidrift_ml`. The
//! test compares them with `check.json`, which comes with every deployed model.
//!
//! [`CommonTypos`] uses the same words, but no model.

macro_rules! released {
    ($file:literal) => {
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../ML/model/released/", $file)
    };
}

mod network;
mod pieces;
mod typos;
mod weights;
mod words;

use lexidrift_core::feedback::Swaps;
use lexidrift_core::live::{Answer, Question};
use network::Network;
use pieces::Pieces;
use serde::Deserialize;
use std::fs;
use std::path::Path;
pub use typos::CommonTypos;
use typos::{COMMON, short_form};
use weights::Weights;
use words::Words;

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Words before and after take at most this many pieces each, as in training.
const MOST_PIECES: usize = 8;

/// `model.toml`: what the model is, and how careful to be with it.
#[derive(Deserialize)]
struct About {
    version: String,
    lang: String,
    model: Shape,
    gate: Gate,
}

#[derive(Deserialize)]
struct Shape {
    shape: String,
    pieces: usize,
    candidates: usize,
}

/// How much better another word must be before anything is changed.
#[derive(Deserialize)]
struct Gate {
    /// Without `together`.
    not_a_word: f32,
    /// The gate when the closeness of a word counts too, as for [`CommonTypos`], and this share of the score of
    /// the model. Not every model has these two.
    together: Option<f64>,
    share: Option<f64>,
    /// When the person made this swap before.
    real_word: f32,
    /// For any other real word: only suggest the better one. Not every model has this.
    suggest: Option<f32>,
}

pub struct Model {
    about: About,
    words: Words,
    pieces: Pieces,
    network: Network,
}

impl Model {
    /// The one that came with the app.
    pub fn built_in() -> Result<Self, String> {
        Self::read(
            include_str!(released!("model.toml")),
            include_str!(released!("config.json")),
            include_str!(released!("vocab.txt")),
            include_bytes!(released!("model.safetensors")),
        )
    }

    /// The person's own refined one from their data folder, or else the built-in one.
    pub fn open(data: &Path) -> Result<Self, String> {
        let store = data.join("model");
        let number = fs::read_to_string(store.join("current.txt")).unwrap_or_default();
        let number = number.trim();
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            return Self::built_in();
        }
        let folder = store.join(number);
        let text = |name: &str| fs::read_to_string(folder.join(name)).map_err(|e| format!("{name}: {e}"));
        let weights = fs::read(folder.join("model.safetensors")).map_err(|e| e.to_string());
        let own = weights
            .and_then(|w| Self::read(&text("model.toml")?, &text("config.json")?, &text("vocab.txt")?, &w));
        // One for an older version waits until it is refined again.
        own.or_else(|_| Self::built_in())
    }

    fn read(about: &str, config: &str, vocab: &str, weights: &[u8]) -> Result<Self, String> {
        let about: About = toml::from_str(about).map_err(|e| e.to_string())?;
        if about.version != VERSION {
            return Err(format!("the model is for version {}, this is {VERSION}", about.version));
        }
        if about.model.shape != "fill_the_gap" {
            return Err(format!("this version cannot run a model of the kind {}", about.model.shape));
        }
        let network = Network::read(config, &Weights::read(weights)?)?;
        let vocab: Vec<&str> = vocab.split('\n').map(|line| line.trim_end_matches('\r')).collect();
        Ok(Self { words: Words::new(&vocab), pieces: Pieces::new(&vocab)?, network, about })
    }

    /// What to do with the word. `None` when it cannot tell, such as for another language. `own` are the words this person has typed for each other before.
    pub fn fix(&self, question: &Question, own: &Swaps) -> Option<Answer> {
        let typed = question.typed.as_str();
        let plain = !typed.is_empty() && typed.bytes().all(|b| b.is_ascii_lowercase());
        if question.lang != self.about.lang || !plain {
            return None;
        }
        // A real word can only be wrong in its sentence, and that is easy to misjudge.
        let real = question.is_word || self.words.has(typed);
        if let Some(form) = short_form(typed).filter(|_| !real) {
            return Some(Answer::Change(form.to_owned()));
        }
        let choices = self.words.candidates(typed, self.about.model.candidates);
        if choices.len() < 2 {
            return Some(Answer::Leave);
        }
        let scores = self.scores(&question.before, typed, &choices);
        let gate = &self.about.gate;
        if let (Some(together), Some(share), false) = (gate.together, gate.share, real) {
            let score = |(word, score): (&&str, &f32)| {
                share * f64::from(score - scores[0]) - self.words.distance(typed, word, COMMON)
            };
            let all = choices.iter().zip(&scores).skip(1);
            let (word, best) = all.map(|one| (one.0, score(one))).max_by(|a, b| a.1.total_cmp(&b.1))?;
            let sure = best > together;
            return Some(if sure { Answer::Change((*word).to_owned()) } else { Answer::Leave });
        }
        let (word, best) = choices.iter().zip(&scores).skip(1).max_by(|a, b| a.1.total_cmp(b.1))?;
        let better = best - scores[0];
        let sure = if real {
            own.contains(&(typed.to_owned(), (*word).to_owned())) && better > gate.real_word
        } else {
            better > gate.not_a_word
        };
        let maybe = real && gate.suggest.is_some_and(|enough| better > enough);
        Some(match (*word).to_owned() {
            word if sure => Answer::Change(word),
            word if maybe => Answer::Suggest(word),
            _ => Answer::Leave,
        })
    }

    /// One score for each choice. The first choice is what was typed.
    fn scores(&self, before: &str, typed: &str, choices: &[&str]) -> Vec<f32> {
        let mut end = self.pieces.ids(typed);
        end.truncate(MOST_PIECES);
        let before = self.pieces.ids(before);
        let room = self.about.model.pieces - end.len() - 4;
        let before = &before[before.len().saturating_sub(room)..];
        let [start, gap, stop] = self.pieces.special;
        let read: Vec<usize> =
            [&[start], before, &[gap, stop], &end, &[stop]].into_iter().flatten().copied().collect();
        let ids: Vec<Option<usize>> = choices.iter().map(|word| self.words.id(word)).collect();
        let features: Vec<_> = choices.iter().map(|word| self.words.features(typed, word)).collect();
        // Everything after the first stop is the second part.
        self.network.scores(&read, before.len() + 1, before.len() + 3, &ids, &features)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Check {
        before: String,
        typed: String,
        choices: Vec<String>,
        scores: Vec<f32>,
    }

    /// Python wrote these when the model was deployed.
    #[test]
    fn gives_the_same_answers_as_in_training() {
        let model = Model::built_in().unwrap();
        let checks: Vec<Check> = serde_json::from_str(include_str!(released!("check.json"))).unwrap();
        assert!(checks.len() > 200);
        for check in checks {
            let choices = model.words.candidates(&check.typed, model.about.model.candidates);
            assert_eq!(choices, check.choices, "{}", check.typed);
            let scores = model.scores(&check.before, &check.typed, &choices);
            for ((ours, theirs), word) in scores.iter().zip(&check.scores).zip(&choices) {
                assert!((ours - theirs).abs() < 0.01, "{} {word}: {ours} {theirs}", check.typed);
            }
        }
    }

    #[test]
    fn real_words_only_change_when_the_person_mixes_them_up() {
        let model = Model::built_in().unwrap();
        let ask = |before: &str, typed: &str, is_word| Question {
            lang: "en".into(),
            before: before.into(),
            typed: typed.into(),
            is_word,
        };
        let none = Swaps::new();
        assert_eq!(
            model.fix(&ask("I got a letter ", "frmo", false), &none),
            Some(Answer::Change("from".into()))
        );
        let only_suggested = |typed: &str, real| {
            model
                .fix(&ask("I got a letter ", typed, real), &none)
                .is_none_or(|answer| !matches!(answer, Answer::Change(_)))
        };
        assert!(only_suggested("frmo", true), "the computer knows it");
        assert!(only_suggested("form", true));
        let own = Swaps::from([("form".to_owned(), "from".to_owned())]);
        assert_eq!(
            model.fix(&ask("I got a letter ", "form", true), &own),
            Some(Answer::Change("from".into()))
        );
        assert_eq!(
            model.fix(&ask("Please fill in the ", "form", true), &own),
            Some(Answer::Leave),
            "right here"
        );
        let arabic = Question { lang: "ar".into(), ..ask("", "teh", false) };
        assert_eq!(model.fix(&arabic, &none), None);
        for odd in ["", "don't", "x1", "\u{645}"] {
            assert_eq!(model.fix(&ask("", odd, false), &none), None, "{odd}");
        }
        assert_eq!(model.fix(&ask("", &"a".repeat(80), false), &none), Some(Answer::Leave));
        let than = Answer::Suggest("than".into());
        assert_eq!(
            model.fix(&ask("My brother is taller ", "then", true), &none),
            Some(than),
            "only suggested"
        );
        assert_eq!(model.fix(&ask("We ate and ", "then", true), &none), Some(Answer::Leave));
        assert_eq!(model.fix(&ask("I ", "dont", false), &none), Some(Answer::Change("don't".into())));
        // The simple fixer alone makes `plates` of this one.
        assert_eq!(model.fix(&ask("She teaches ", "pilates", false), &none), Some(Answer::Leave));
        let long = "every word before this one, and \u{4f60}\u{e9} \u{1f600} ".repeat(40);
        let _ = model.fix(&ask(&long, "teh", false), &none);
    }

    #[test]
    fn a_model_for_another_version_or_a_damaged_one_is_refused() {
        let about = include_str!(released!("model.toml"));
        let read = |about: &str, weights: &[u8]| {
            Model::read(
                about,
                include_str!(released!("config.json")),
                include_str!(released!("vocab.txt")),
                weights,
            )
            .err()
        };
        let weights = include_bytes!(released!("model.safetensors"));
        let other = about.replacen(&format!("version = \"{VERSION}\""), "version = \"0.0.0\"", 1);
        assert!(read(&other, weights).unwrap().contains("0.0.0"));
        assert!(read(&about.replace("fill_the_gap", "other"), weights).unwrap().contains("other"));
        for damaged in [&weights[..0], &weights[..100], &weights[..weights.len() / 2]] {
            assert!(read(about, damaged).is_some());
        }
    }

    #[test]
    fn a_damaged_own_model_falls_back_to_the_built_in_one() {
        let data = std::env::temp_dir().join(format!("lexidrift-model-{}", std::process::id()));
        fs::create_dir_all(data.join("model/1")).unwrap();
        for number in ["1", "../1", ""] {
            fs::write(data.join("model/current.txt"), number).unwrap();
            assert!(Model::open(&data).is_ok());
        }
        fs::remove_dir_all(data).unwrap();
    }
}
