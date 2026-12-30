//! Makes `data/synthetic`: right sentences, and how made-up people would type them. Nothing in it comes from
//! a real person. The same code always makes the same files.
//!
//! `cargo run -p lexidrift-synthetic`

mod trial;
mod typist;

use lexidrift_core::layout::Layout;
use lexidrift_core::rng::Rng;
use lexidrift_core::text::library;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use typist::{Language, Mistake, PEOPLE, seed, types};

/// How often each person types each sentence.
const TIMES: usize = 3;
/// One sentence in this many is kept for testing.
const TEST_EVERY: usize = 5;
const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/synthetic");
const HEADER: &str = "person\tpart\ttyped\tmeant\tmistakes\n";

pub struct Row {
    person: &'static str,
    /// Its sentence is never used for learning.
    test: bool,
    typed: String,
    meant: String,
    mistakes: Vec<Mistake>,
}

fn mixed_up_texts(lang: &str) -> &'static str {
    match lang {
        "ar" => include_str!("../texts/ar.tsv"),
        _ => include_str!("../texts/en.tsv"),
    }
}

/// The practice texts of the app, and sentences with words that are easily mixed up.
fn sentences(lang: &str) -> (Vec<String>, BTreeMap<String, String>) {
    let (mut all, mut mixed_up) = (BTreeSet::new(), BTreeMap::new());
    for paragraph in library(lang).expect("built-in texts").paragraphs {
        for sentence in paragraph.split_inclusive(['.', '!', '?', '\u{61f}']) {
            all.insert(sentence.trim().to_owned());
        }
    }
    for line in mixed_up_texts(lang).lines().filter(|line| !line.starts_with('#')) {
        let [word, other, sentence] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("three columns: {line}")
        };
        mixed_up.entry(word.to_owned()).or_insert(other.to_owned());
        all.insert(sentence.to_owned());
    }
    all.remove("");
    let mut all: Vec<String> = all.into_iter().collect();
    // Mixed well, but always the same way.
    all.sort_by_key(|sentence| seed(&[sentence]));
    (all, mixed_up)
}

fn rows(layout: &Layout) -> Vec<Row> {
    let (sentences, mixed_up) = sentences(&layout.lang);
    let language = Language { layout: layout.clone(), mixed_up };
    let mut rows = Vec::new();
    for person in &PEOPLE {
        let mut rng = Rng::new(seed(&[person.name, &layout.lang]));
        for _ in 0..TIMES {
            for (i, meant) in sentences.iter().enumerate() {
                let (typed, mistakes) = types(person, &language, meant, &mut rng);
                let test = i % TEST_EVERY == 0;
                rows.push(Row { person: person.name, test, typed, meant: meant.clone(), mistakes });
            }
        }
    }
    rows
}

fn table(rows: &[Row]) -> String {
    let mut text = HEADER.to_owned();
    for row in rows {
        let mistakes: Vec<String> = row
            .mistakes
            .iter()
            .map(|m| {
                let how = if m.habit { "habit" } else { "slip" };
                format!("{}>{} {} {how}", m.typed, m.meant, m.kind.name())
            })
            .collect();
        let part = if row.test { "test" } else { "learn" };
        text += &format!("{}\t{part}\t{}\t{}\t{}\n", row.person, row.typed, row.meant, mistakes.join("; "));
    }
    text
}

fn main() -> Result<(), String> {
    for layout in Layout::built_in() {
        let rows = rows(&layout);
        let path = Path::new(FOLDER).join(format!("{}.tsv", layout.lang));
        std::fs::write(&path, table(&rows)).map_err(|e| format!("{}: {e}", path.display()))?;
        let clean = rows.iter().filter(|r| r.mistakes.is_empty()).count();
        println!("{}: {} lines, {clean} without a mistake", layout.lang, rows.len());
        match trial::run(&layout, &rows) {
            Some(s) => println!(
                "  corrector on the test part: {} of {} mistakes fixed, {} changed into another wrong word, \
                 {} of {} right words spoiled",
                s.fixed, s.mistakes, s.wrong, s.spoiled, s.right_words
            ),
            None => println!("  no word list on this computer, so the corrector was not tried"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_are_up_to_date() {
        for layout in Layout::built_in() {
            let path = Path::new(FOLDER).join(format!("{}.tsv", layout.lang));
            let saved = std::fs::read_to_string(&path).unwrap().replace('\r', "");
            assert!(saved == table(&rows(&layout)), "run: cargo run -p lexidrift-synthetic");
        }
    }

    #[test]
    fn every_line_can_be_checked() {
        for layout in Layout::built_in() {
            let rows = rows(&layout);
            let test: BTreeSet<&str> = rows.iter().filter(|r| r.test).map(|r| r.meant.as_str()).collect();
            for row in &rows {
                let (typed, meant): (Vec<_>, Vec<_>) =
                    (row.typed.split(' ').collect(), row.meant.split(' ').collect());
                assert_eq!(typed.len(), meant.len(), "{}", row.typed);
                let wrong = typed.iter().zip(&meant).filter(|(a, b)| a != b).count();
                assert_eq!(wrong, row.mistakes.len(), "{}", row.typed);
                assert_eq!(
                    row.test,
                    test.contains(row.meant.as_str()),
                    "a test sentence is never learned from"
                );
            }
            let clean = rows.iter().filter(|r| r.mistakes.is_empty()).count();
            assert!(clean * 4 > rows.len(), "enough right sentences: {clean} of {}", rows.len());
        }
    }

    #[test]
    fn right_words_stay_right() {
        for layout in Layout::built_in() {
            if let Some(score) = trial::run(&layout, &rows(&layout)) {
                assert_eq!(score.spoiled, 0, "{score:?}");
            }
        }
    }
}
