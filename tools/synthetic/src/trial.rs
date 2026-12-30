//! Tries the corrector on the made-up typing: it learns from one part and corrects the other.

use crate::Row;
use lexidrift_core::correct::Corrector;
use lexidrift_core::keyboard::NoticedWord;
use lexidrift_core::layout::Layout;
use lexidrift_core::profile::learn;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Default)]
pub struct Score {
    pub mistakes: usize,
    pub fixed: usize,
    /// Changed into a word that was not meant either.
    pub wrong: usize,
    pub right_words: usize,
    /// Right words that were changed.
    pub spoiled: usize,
}

/// `None` when this computer has no word list for the language.
pub fn run(layout: &Layout, rows: &[Row]) -> Option<Score> {
    let dictionary = lexidrift_words::open(&layout.lang, Path::new(""))?;
    let mut people: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for row in rows {
        people.entry(row.person).or_default().push(row);
    }
    let mut score = Score::default();
    for rows in people.values() {
        let mut seen: BTreeMap<(String, String), usize> = BTreeMap::new();
        for mistake in rows.iter().filter(|r| !r.test).flat_map(|r| &r.mistakes) {
            *seen.entry((mistake.typed.to_lowercase(), mistake.meant.to_lowercase())).or_default() += 1;
        }
        let noticed: Vec<NoticedWord> = seen
            .into_iter()
            .map(|((typed, word), count)| NoticedWord {
                lang: layout.lang.clone(),
                typed,
                word,
                count,
                days: count,
                last_day: 0,
            })
            .collect();
        let profile = learn(&[], &noticed, layout, Some(&*dictionary));
        let corrector = Corrector::new(&profile, &*dictionary);
        for row in rows.iter().filter(|r| r.test) {
            let after = corrector.text(&row.typed).text;
            for ((typed, after), meant) in
                row.typed.split(' ').zip(after.split(' ')).zip(row.meant.split(' '))
            {
                if typed == meant {
                    score.right_words += 1;
                    score.spoiled += usize::from(after != meant);
                } else {
                    score.mistakes += 1;
                    score.fixed += usize::from(after == meant);
                    score.wrong += usize::from(after != meant && after != typed);
                }
            }
        }
    }
    Some(score)
}
