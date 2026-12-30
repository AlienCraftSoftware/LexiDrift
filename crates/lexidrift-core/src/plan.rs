//! Decides what the next round is, and builds its lines.

use crate::layout::Layout;
use crate::record::{Cue, Source};
use crate::rng::Rng;
use crate::text::{as_heard, library, split_lines};

const PARAGRAPH_LINES: usize = 5;
const WORD_LINES: usize = 5;
const WORDS_PER_LINE: usize = 4;
const LETTER_LINES: usize = 8;
const LETTERS_PER_LINE: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Shown on screen when the cue is visible.
    pub shown: String,
    /// Given to the voice when the cue is spoken.
    pub spoken: String,
    /// What should be typed.
    pub target: String,
}

/// The combination practised least so far, so the comparisons between seeing and hearing, and
/// between words and random letters, always rest on similar amounts of typing.
pub fn least_practised(done: &[(Source, Cue)], sources: &[Source], cues: &[Cue]) -> (Source, Cue) {
    let mut best = None;
    for (c, &cue) in cues.iter().enumerate() {
        for i in 0..sources.len() {
            // Start each cue on a different source, so neighbouring rounds feel different.
            let source = sources[(i + c) % sources.len()];
            let count = done.iter().filter(|d| **d == (source, cue)).count();
            let cue_count = done.iter().filter(|d| d.1 == cue).count();
            let rank = (count, cue_count);
            if best.is_none_or(|(r, _)| rank < r) {
                best = Some((rank, (source, cue)));
            }
        }
    }
    best.expect("at least one source and one cue").1
}

/// Lines for a paragraph, words or letters round.
pub fn built_in_lines(source: Source, cue: Cue, layout: &Layout, rng: &mut Rng) -> Result<Vec<Line>, String> {
    let texts =
        || library(&layout.lang).ok_or_else(|| format!("no built-in texts for language {}", layout.lang));
    match source {
        Source::Paragraph => {
            let texts = texts()?;
            let mut lines = split_lines(rng.pick(&texts.paragraphs));
            lines.truncate(PARAGRAPH_LINES);
            Ok(lines.iter().map(|l| text_line(l, cue)).collect())
        }
        Source::Words => {
            let texts = texts()?;
            Ok((0..WORD_LINES)
                .map(|_| {
                    let mut words: Vec<&str> = Vec::new();
                    while words.len() < WORDS_PER_LINE {
                        let word = *rng.pick(&texts.words);
                        if !words.contains(&word) {
                            words.push(word);
                        }
                    }
                    let mut line = text_line(&words.join(" "), cue);
                    line.spoken = words.join(", ");
                    line
                })
                .collect())
        }
        Source::Letters => {
            let letters = layout.letters();
            Ok((0..LETTER_LINES)
                .map(|_| {
                    let group: Vec<char> = (0..LETTERS_PER_LINE).map(|_| *rng.pick(&letters)).collect();
                    let text: String = group.iter().collect();
                    let spoken = group.iter().map(char::to_string).collect::<Vec<_>>().join(", ");
                    Line { shown: text.clone(), spoken, target: text }
                })
                .collect())
        }
        Source::Book => Err("book lines come from the user's own text".to_owned()),
    }
}

/// A line of ordinary text for the given cue.
pub fn text_line(text: &str, cue: Cue) -> Line {
    Line {
        shown: text.to_owned(),
        spoken: text.to_owned(),
        target: if cue == Cue::Hear { as_heard(text) } else { text.to_owned() },
    }
}
