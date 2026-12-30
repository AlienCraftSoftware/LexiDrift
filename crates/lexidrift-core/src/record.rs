//! What is saved. Only raw facts are stored; every measurement is worked out from them again, so a
//! better analysis later also improves old sessions.
//!
//! A session is JSON Lines: one [`SessionHeader`], then one [`Trial`] per finished line of typing.

use serde::{Deserialize, Serialize};

pub const SCHEMA: u32 = 1;

/// Where the text came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Paragraph,
    Words,
    Letters,
    Book,
}

/// How the text was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cue {
    See,
    Hear,
    Both,
}

impl Cue {
    pub fn is_spoken(self) -> bool {
        self != Self::See
    }
    pub fn is_shown(self) -> bool {
        self != Self::Hear
    }
}

/// Which kind of device was typed on. Timings from different devices must not be mixed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    Keyboard,
    Touch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionHeader {
    pub schema: u32,
    /// Milliseconds since 1970, UTC.
    pub started_ms: u64,
    pub app: String,
    pub input: Input,
}

/// One key going down or up. Times are microseconds since the line appeared.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyEvent {
    pub t: u64,
    pub code: String,
    pub down: bool,
    /// The characters this press typed, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The key was held and repeated by itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repeat: bool,
    /// Touch screens only: where the finger landed, in key widths from the centre of the key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touch: Option<[f32; 2]>,
}

/// The voice starting or finishing, in microseconds since the line appeared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeechMark {
    pub t: u64,
    pub started: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trial {
    pub round: u32,
    pub line: u32,
    pub layout: String,
    pub source: Source,
    pub cue: Cue,
    /// What should have been typed.
    pub target: String,
    /// What was in the box at the end.
    pub typed: String,
    pub shown_ms: u64,
    pub duration_us: u64,
    /// Times the user asked to hear it again.
    pub replays: u32,
    pub speech: Vec<SpeechMark>,
    pub keys: Vec<KeyEvent>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub header: SessionHeader,
    pub trials: Vec<Trial>,
    /// The last line was cut off, as happens if the computer loses power while saving.
    pub cut_off: bool,
}

impl Session {
    pub fn parse(jsonl: &str) -> Result<Self, String> {
        let mut lines = jsonl.lines();
        let header: SessionHeader = serde_json::from_str(lines.next().ok_or("empty session file")?)
            .map_err(|e| format!("header: {e}"))?;
        if header.schema != SCHEMA {
            return Err(format!("schema {} is not supported", header.schema));
        }
        let mut trials = Vec::new();
        let mut cut_off = false;
        let body: Vec<&str> = lines.collect();
        for (i, line) in body.iter().enumerate() {
            match serde_json::from_str(line) {
                Ok(trial) => trials.push(trial),
                // Only an unfinished last line can be a crash. Anything else is real damage.
                Err(_) if i + 1 == body.len() && !jsonl.ends_with('\n') => cut_off = true,
                Err(e) => return Err(format!("line {}: {e}", i + 2)),
            }
        }
        Ok(Self { header, trials, cut_off })
    }
}
