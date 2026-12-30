//! Cuts text into the word pieces the model reads, the same way as BERT does.

use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// Longer words count as unknown.
const LONGEST: usize = 100;

pub struct Pieces {
    ids: HashMap<String, usize>,
    unknown: usize,
    /// Start, gap and stop.
    pub special: [usize; 3],
}

impl Pieces {
    pub fn new(vocab: &[&str]) -> Result<Self, String> {
        let ids: HashMap<String, usize> =
            vocab.iter().enumerate().map(|(i, piece)| ((*piece).to_owned(), i)).collect();
        let find = |name: &str| ids.get(name).copied().ok_or_else(|| format!("the word list has no {name}"));
        let special = [find("[CLS]")?, find("[MASK]")?, find("[SEP]")?];
        Ok(Self { unknown: find("[UNK]")?, special, ids })
    }

    pub fn ids(&self, text: &str) -> Vec<usize> {
        let mut words: Vec<String> = vec![String::new()];
        for c in text.chars().filter(|c| !is_control(*c)) {
            if c.is_whitespace() {
                words.push(String::new());
            } else if is_sign(c) || is_chinese(c) {
                words.extend([c.to_string(), String::new()]);
            } else {
                let plain = c.to_lowercase().nfd().filter(|c| !is_combining_mark(*c));
                words.last_mut().expect("never empty").extend(plain);
            }
        }
        words.iter().filter(|word| !word.is_empty()).flat_map(|word| self.cut(word)).collect()
    }

    /// The longest piece that fits, again and again.
    fn cut(&self, word: &str) -> Vec<usize> {
        let letters: Vec<char> = word.chars().collect();
        let (mut found, mut start) = (Vec::new(), 0);
        while start < letters.len() && letters.len() <= LONGEST {
            let longest = (start + 1..=letters.len()).rev().find_map(|end| {
                let piece: String = letters[start..end].iter().collect();
                let id = self.ids.get(&if start > 0 { format!("##{piece}") } else { piece })?;
                Some((*id, end))
            });
            let Some((id, end)) = longest else { return vec![self.unknown] };
            found.push(id);
            start = end;
        }
        if found.is_empty() { vec![self.unknown] } else { found }
    }
}

fn is_control(c: char) -> bool {
    c.is_control() && !matches!(c, '\t' | '\n' | '\r')
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{feff}' | '\u{fffd}')
}

fn is_sign(c: char) -> bool {
    c.is_ascii_punctuation()
        || matches!(c, '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{205e}' | '«' | '»' | '¿' | '¡')
}

fn is_chinese(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{2fa1f}')
}
