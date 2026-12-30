//! Practice texts: the built-in ones, and cleaning up text the user brings.

use crate::layout::Layout;

/// Longest line in characters. Short lines are easier to keep in your head.
const LINE_CHARS: usize = 34;

pub struct Library {
    pub paragraphs: Vec<&'static str>,
    pub words: Vec<&'static str>,
}

/// Built-in texts for a language, or `None` if there are none yet.
pub fn library(lang: &str) -> Option<Library> {
    let (paragraphs, words) = match lang {
        "en" => (include_str!("../texts/en-paragraphs.txt"), include_str!("../texts/en-words.txt")),
        "ar" => (include_str!("../texts/ar-paragraphs.txt"), include_str!("../texts/ar-words.txt")),
        _ => return None,
    };
    Some(Library {
        paragraphs: paragraphs.lines().filter(|l| !l.trim().is_empty()).collect(),
        words: words.split_whitespace().collect(),
    })
}

/// Rewrites text so every character can be typed on the layout: plain quotes and dashes, single
/// spaces, no Arabic vowel marks. Characters with no key are dropped.
pub fn clean(text: &str, layout: &Layout) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let c = match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201C}' | '\u{201D}' | '«' | '»' => '"',
            '\u{2010}'..='\u{2015}' => '-',
            '\u{064B}'..='\u{0652}' | '\u{0670}' | '\u{0640}' => continue,
            '…' => '.',
            c if c.is_whitespace() => ' ',
            c => c,
        };
        if c == ' ' {
            if !out.ends_with(' ') && !out.is_empty() {
                out.push(' ');
            }
        } else if layout.key_for(c).is_some() || c == '\'' && layout.lang == "en" {
            out.push(c);
        }
    }
    out.trim_end().to_owned()
}

pub fn is_punctuation(c: char) -> bool {
    !c.is_alphanumeric() && c != ' ' && c != '\''
}

/// What a listener is expected to type: no capitals or punctuation, since neither can be heard.
pub fn as_heard(text: &str) -> String {
    let kept: String =
        text.chars().map(|c| if c == '-' { ' ' } else { c }).filter(|c| !is_punctuation(*c)).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Cuts text into short lines, preferring to end a line at the end of a sentence or clause.
pub fn split_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let length = line.chars().count();
        let clause_ended = line.ends_with(['.', '!', '?', '؟', ',', '،', ';', '؛']);
        if length > 0
            && (length + 1 + word.chars().count() > LINE_CHARS || clause_ended && length > LINE_CHARS / 2)
        {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
