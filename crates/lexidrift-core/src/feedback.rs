//! What someone's own corrections teach. Saved as `feedback.jsonl`, one correction a line, and read again by
//! `ML/RLHF`.

use crate::keyboard::Noticed;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Real words this person typed for other ones: typed, meant.
pub type Swaps = BTreeSet<(String, String)>;
/// Once may be chance, or a change of mind.
const OFTEN: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Correction {
    pub lang: String,
    /// The words before it. Empty unless the person wants them kept.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub before: String,
    pub typed: String,
    pub right: String,
    /// The fix the person took back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

/// The words someone typed for each other often enough to count on. A damaged line is skipped.
pub fn swaps(lang: &str, lines: &str, noticed: &Noticed) -> Swaps {
    let mut times: BTreeMap<(String, String), usize> = BTreeMap::new();
    let lines = lines.lines().filter_map(|line| serde_json::from_str::<Correction>(line).ok());
    for c in lines.filter(|c| c.lang == lang && c.typed != c.right) {
        *times.entry((c.typed, c.right)).or_default() += 1;
    }
    for pair in noticed.words.iter().filter(|pair| pair.lang == lang) {
        // The same correction may be in both.
        let times = times.entry((pair.typed.clone(), pair.word.clone())).or_default();
        *times = pair.count.max(*times);
    }
    times.into_iter().filter(|(_, times)| *times >= OFTEN).map(|(pair, _)| pair).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twice_counts_and_damage_does_not() {
        let line = r#"{"lang":"en","typed":"form","right":"from"}"#;
        let kept = r#"{"lang":"en","typed":"teh","right":"teh","refused":"the"}"#;
        let lines =
            [line, "{broken", kept, kept, line, r#"{"lang":"ar","typed":"a","right":"b"}"#].join("\n");
        let mut noticed = Noticed::default();
        noticed.add("en", "becuse".into(), "because".into(), 1);
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!(swaps("en", &lines, &noticed), Swaps::from([pair("form", "from")]));
        noticed.add("en", "becuse".into(), "because".into(), 1);
        assert!(swaps("en", &lines, &noticed).contains(&pair("becuse", "because")));
        let mut both = Noticed::default();
        both.add("en", "form".into(), "from".into(), 1);
        assert_eq!(swaps("en", line, &both), Swaps::new(), "one correction, saved in two files");
    }
}
