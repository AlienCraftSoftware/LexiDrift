//! Keyboard layouts. A layout says what each physical key types; the key positions are shared.
//!
//! Keys are named by position with the W3C `code` names ("KeyQ" is the key right of Tab on every
//! layout), so one finger movement can be compared across languages.

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct Layout {
    pub id: String,
    pub name: String,
    /// Two-letter language code. Picks the practice texts and the voice.
    pub lang: String,
    pub rtl: bool,
    /// Physical key to `[plain, shifted]` output. One key may type two characters (Arabic lam-alef).
    keys: BTreeMap<String, [String; 2]>,
}

const BUILT_IN: [&str; 2] =
    [include_str!("../layouts/en-us-qwerty.json"), include_str!("../layouts/ar-windows-101.json")];

impl Layout {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let layout: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        for code in layout.keys.keys() {
            if key_position(code).is_none() {
                return Err(format!("layout {}: unknown key {code}", layout.id));
            }
        }
        Ok(layout)
    }

    pub fn built_in() -> Vec<Self> {
        BUILT_IN.iter().map(|json| Self::from_json(json).expect("built-in layout is valid")).collect()
    }

    /// What a key press types, or `None` if the key types nothing.
    pub fn output(&self, code: &str, shift: bool, caps: bool) -> Option<&str> {
        let [plain, shifted] = self.keys.get(code)?;
        // Caps Lock only affects letters whose shifted form is their capital.
        let cased = plain.to_uppercase() == *shifted && plain != shifted;
        let out = if shift != (caps && cased) { shifted } else { plain };
        (!out.is_empty()).then_some(out)
    }

    /// The physical key that types exactly this character, and whether it needs Shift.
    pub fn key_for(&self, c: char) -> Option<(&str, bool)> {
        let mut buf = [0; 4];
        let wanted: &str = c.encode_utf8(&mut buf);
        [false, true].into_iter().find_map(|shift| {
            self.keys
                .iter()
                .find(|(_, out)| out[usize::from(shift)] == wanted)
                .map(|(code, _)| (code.as_str(), shift))
        })
    }

    /// All keys, with what they type without Shift.
    pub fn keys(&self) -> impl Iterator<Item = (&str, &str)> {
        self.keys.iter().map(|(code, [plain, _])| (code.as_str(), plain.as_str()))
    }

    /// Every letter that has its own key without Shift.
    pub fn letters(&self) -> Vec<char> {
        self.keys
            .values()
            .filter_map(|[plain, _]| {
                let mut chars = plain.chars();
                let first = chars.next()?;
                (chars.next().is_none() && first.is_alphabetic()).then_some(first)
            })
            .collect()
    }
}

/// Centre of a key in key widths: x grows to the right, y grows towards the space bar.
/// This is the standard ANSI row stagger.
pub fn key_position(code: &str) -> Option<(f32, f32)> {
    const ROWS: [(f32, &[&str]); 4] = [
        (
            0.0,
            &[
                "Backquote",
                "Digit1",
                "Digit2",
                "Digit3",
                "Digit4",
                "Digit5",
                "Digit6",
                "Digit7",
                "Digit8",
                "Digit9",
                "Digit0",
                "Minus",
                "Equal",
            ],
        ),
        (
            1.5,
            &[
                "KeyQ",
                "KeyW",
                "KeyE",
                "KeyR",
                "KeyT",
                "KeyY",
                "KeyU",
                "KeyI",
                "KeyO",
                "KeyP",
                "BracketLeft",
                "BracketRight",
                "Backslash",
            ],
        ),
        (
            1.75,
            &["KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL", "Semicolon", "Quote"],
        ),
        (2.25, &["KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period", "Slash"]),
    ];
    if code == "Space" {
        return Some((6.5, 4.0));
    }
    ROWS.iter().enumerate().find_map(|(row, (start, codes))| {
        let col = codes.iter().position(|c| *c == code)?;
        Some((start + col as f32, row as f32))
    })
}

/// Whether the left hand types this key in touch typing. `None` for the space bar.
pub fn is_left_hand(code: &str) -> Option<bool> {
    const LAST_LEFT: [f32; 4] = [5.0, 5.5, 5.75, 6.25];
    let (x, y) = key_position(code)?;
    LAST_LEFT.get(y as usize).map(|last| x <= *last)
}
