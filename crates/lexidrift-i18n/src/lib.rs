//! Every word LexiDrift shows, in the user's language.
//!
//! The words are in `i18n/*.tsv`, one file for each language. English is the source: its rows become
//! the constants in [`id`], so a text that does not exist cannot be asked for. A text that a language
//! lacks is shown in English. Set up as in NoteCraft, with the same file format and library.

pub mod explain;

use craft_i18n::{Format, I18n, Lang};
use std::fmt::Display;
use std::sync::LazyLock;

include!(concat!(env!("OUT_DIR"), "/catalogs.rs"));

/// Use the computer's language, or English when the app is not finished in it.
pub const AUTO: &str = "auto";

/// Starts a sentence from the right. A sentence made only of filled places, such as `{first}، {second}`,
/// has no letter of its own to show its direction, and its parts would change places.
const RIGHT_TO_LEFT: char = '\u{200F}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text {
    id: &'static str,
    english: &'static str,
}

/// Words that change with a number, `{n}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plural {
    one: &'static str,
    other: &'static str,
}

/// The languages the app can be used in.
static FOR_APP: LazyLock<I18n> = LazyLock::new(|| I18n::new(CATALOGS, FINISHED).0);
/// Every language, for documents.
static FOR_DOCUMENTS: LazyLock<I18n> = LazyLock::new(|| {
    let codes: Vec<&str> = CATALOGS.iter().map(|c| c.0).collect();
    I18n::new(CATALOGS, &codes).0
});

/// Translates into one language.
#[derive(Clone, Copy)]
pub struct Translator {
    catalogs: &'static I18n,
    language: Lang,
}

impl Translator {
    /// For the app: a language code, or [`AUTO`]. An unknown code counts as [`AUTO`].
    pub fn new(choice: &str) -> Self {
        let catalogs = &*FOR_APP;
        let language = catalogs.from_code(choice).unwrap_or_else(|| catalogs.system_lang());
        Self { catalogs, language }
    }

    /// The languages to choose from in the app, English first.
    pub fn for_app() -> impl Iterator<Item = Self> {
        FOR_APP.languages().into_iter().map(|language| Self { catalogs: &FOR_APP, language })
    }

    /// Every language, also those only used in documents, English first.
    pub fn for_documents() -> impl Iterator<Item = Self> {
        FOR_DOCUMENTS.languages().into_iter().map(|language| Self { catalogs: &FOR_DOCUMENTS, language })
    }

    pub fn code(self) -> &'static str {
        self.catalogs.code(self.language)
    }

    /// The language's name in that language.
    pub fn name(self) -> &'static str {
        self.catalogs.name(self.language)
    }

    pub fn rtl(self) -> bool {
        self.catalogs.rtl(self.language)
    }

    pub fn text(self, text: Text) -> &'static str {
        self.catalogs.tid(self.language, text.id, text.english)
    }

    /// Puts values in the `{places}` of a text. Whole sentences only: word order differs by language.
    pub fn fill(self, text: Text, values: &[(&str, &dyn Display)]) -> String {
        let values: Vec<_> = values.iter().map(|(place, value)| (*place, value.to_string())).collect();
        let values: Vec<_> = values.iter().map(|(place, value)| (*place, value.as_str())).collect();
        let sentence = craft_i18n::fmt(self.text(text), &values);
        if self.rtl() { format!("{RIGHT_TO_LEFT}{sentence}") } else { sentence }
    }

    /// `1 key`, `2.5 keys`: up to two digits after the point, and only as many as needed.
    pub fn count(self, words: Plural, n: f64) -> String {
        let decimals = (0..2).find(|&d| (n * 10f64.powi(d)).fract() == 0.0).unwrap_or(2) as usize;
        self.catalogs.trn_decimal(self.language, n, decimals, words.one, words.other)
    }

    /// A number as the computer's region writes it.
    pub fn number(self, n: f64, decimals: usize) -> String {
        self.catalogs.format().number(n, decimals)
    }

    /// `percent` is out of 100.
    pub fn percent(self, percent: f64) -> String {
        self.catalogs.format().percent(percent / 100.0, 0)
    }
}

/// Writes numbers in the app as this region does (`en-US`), not as the computer does.
pub fn set_region(tag: &str) {
    FOR_APP.set_format(Format::from_tag(tag));
}
