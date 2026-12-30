//! Themes: light and dark, each with nine accents, 18 in all. Every interface takes its colours from
//! [`Tokens`] and names none itself, so all of them look the same and stay readable.
//!
//! Adapted from NoteCraft's `theme.rs` (see `THIRD_PARTY.md`). `Coral` is the brand (`docs/brand/style.md`), and
//! `Cream` is LexiDrift's own too.

mod rgb;
mod tokens;

pub use rgb::{Rgb, contrast};
pub use tokens::Tokens;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

/// How the mode is chosen: fixed, or the same as the computer's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModeChoice {
    #[default]
    Light,
    Dark,
    System,
}

impl ModeChoice {
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::System];

    pub fn resolve(self, system: Mode) -> Mode {
        match self {
            Self::Light => Mode::Light,
            Self::Dark => Mode::Dark,
            Self::System => system,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    /// The coral of the logo on warm paper.
    #[default]
    Coral,
    /// Black, white and thick edges, for people who need the strongest difference.
    Contrast,
    /// Dark ink on cream: softer than black on white.
    Cream,
    Purple,
    Red,
    Green,
    Yellow,
    Blue,
    Gray,
}

impl Accent {
    pub const ALL: [Self; 9] = [
        Self::Coral,
        Self::Contrast,
        Self::Cream,
        Self::Purple,
        Self::Red,
        Self::Green,
        Self::Yellow,
        Self::Blue,
        Self::Gray,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub mode: Mode,
    pub accent: Accent,
}

impl Theme {
    pub fn all() -> impl Iterator<Item = Self> {
        [Mode::Light, Mode::Dark]
            .into_iter()
            .flat_map(|mode| Accent::ALL.into_iter().map(move |accent| Self { mode, accent }))
    }

    pub fn tokens(self) -> Tokens {
        Tokens::new(self)
    }
}
