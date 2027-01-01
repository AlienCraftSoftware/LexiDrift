//! Prints how fast and how right the model is in Rust. Run it as `cargo run --release -p lexidrift-bench`:
//! without `--release` the times mean nothing.

use lexidrift_core::feedback::Swaps;
use lexidrift_core::live::{Answer, Question};
use lexidrift_model::{CommonTypos, Model};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

type Done<T> = Result<T, Box<dyn std::error::Error>>;

/// A word as the keyboard sees it, and what was meant.
struct Case {
    question: Question,
    meant: String,
}

fn main() -> Done<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = cases(&std::fs::read_to_string(root.join("data/synthetic/en.tsv"))?);
    let list = lexidrift_words::open("en", Path::new("")).ok_or("no English word list")?;
    let none = Swaps::new();

    println!("| Part | Middle | 95 of 100 | Slowest | Times |\n|---|---|---|---|---|");
    let loads = times(0..20, |_| drop(Model::built_in()));
    row("Loading the model", loads);
    let model = Arc::new(Model::built_in()?);
    row("The model, one word", times(&cases, |case| drop(model.fix(&case.question, &none))));
    // Only slips: for a right word the app does not ask it. The first one also reads its word list.
    let slips: Vec<&Case> = cases.iter().filter(|case| case.question.typed != case.meant).collect();
    let simple = |case: &Case| drop(lexidrift_core::live::Model::fix(&CommonTypos, &case.question));
    row("The simple rule, the first word", times(&slips[..1], |case| simple(case)));
    row("The simple rule, one word", times(slips, simple));
    row("The word list of the computer, one word", times(&cases, |c| _ = list.knows(&c.question.typed)));
    #[cfg(windows)]
    {
        let folder = std::env::temp_dir().join(format!("lexidrift-bench-{}", std::process::id()));
        let wait = Duration::from_secs(1);
        let silent = lexidrift_link::Server::start(&folder, |_| None)?;
        let ask = |case: &Case| drop(lexidrift_link::ask(&folder, &case.question, wait));
        row("Asking the app, without the model", times(&cases, ask));
        drop(silent);
        let answers = model.clone();
        let _app = lexidrift_link::Server::start(&folder, move |q| answers.fix(q, &Swaps::new()))?;
        row("Asking the app, with the model", times(&cases, ask));
    }

    // As in `ML`: only the model, and its own list says what a word is.
    let (mut mistakes, mut fixed, mut wrong, mut right, mut spoiled) = (0, 0, 0, 0, 0);
    for case in &cases {
        let typed = &case.question.typed;
        let after = match model.fix(&case.question, &none) {
            Some(Answer::Change(word)) => word,
            _ => typed.clone(),
        };
        if *typed == case.meant {
            right += 1;
            spoiled += u32::from(after != case.meant);
        } else {
            mistakes += 1;
            fixed += u32::from(after == case.meant);
            wrong += u32::from(after != case.meant && after != *typed);
        }
    }
    println!("\nFixed {fixed} of {mistakes}, wrong word {wrong}, right words spoiled {spoiled} of {right}.");
    Ok(())
}

/// Every plain word of the test sentences. The words before it are already right.
fn cases(table: &str) -> Vec<Case> {
    let mut cases = Vec::new();
    for line in table.lines().skip(1) {
        let mut fields = line.split('\t').skip(1);
        let (Some("test"), Some(typed), Some(meant)) = (fields.next(), fields.next(), fields.next()) else {
            continue;
        };
        let meant: Vec<&str> = meant.split(' ').collect();
        for (i, (typed, right)) in typed.split(' ').zip(&meant).enumerate() {
            if let (Some(typed), Some(right)) = (plain(typed), plain(right)) {
                let (lang, before) = ("en".to_owned(), meant[..i].join(" "));
                cases.push(Case { question: Question { lang, before, typed, is_word: false }, meant: right });
            }
        }
    }
    cases
}

fn plain(word: &str) -> Option<String> {
    let core = word.trim_matches(|c: char| !c.is_alphanumeric());
    (!core.is_empty() && core.bytes().all(|b| b.is_ascii_alphabetic())).then(|| core.to_lowercase())
}

fn times<T>(all: impl IntoIterator<Item = T>, mut work: impl FnMut(T)) -> Vec<Duration> {
    let mut one = |case| {
        let started = Instant::now();
        work(case);
        started.elapsed()
    };
    let mut times: Vec<Duration> = all.into_iter().map(&mut one).collect();
    times.sort_unstable();
    times
}

fn row(name: &str, times: Vec<Duration>) {
    let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize].as_secs_f64() * 1000.0;
    println!("| {name} | {:.3} ms | {:.3} ms | {:.3} ms | {} |", at(0.5), at(0.95), at(1.0), times.len());
}
