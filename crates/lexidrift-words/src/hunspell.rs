//! Word lists in the Hunspell format, for languages that Windows has none for. The person puts the two
//! files for a language, such as `fa.aff` and `fa.dic`, in the `dictionaries` folder.

use lexidrift_core::correct::Dictionary;
use std::fs;
use std::path::Path;
use std::sync::{Arc, OnceLock};

/// The answers of a list that may still be loading.
pub struct FileList(Arc<OnceLock<Option<spellbook::Dictionary>>>);

impl FileList {
    /// `None` when the files are not there. `wait` loads them now; else a big list loads on the side, and
    /// until then every word counts as real, so nothing is changed.
    pub fn open(lang: &str, folder: &Path, wait: bool) -> Option<Self> {
        // A language code only, so that it cannot lead to another folder.
        let plain = !lang.is_empty() && lang.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        let [rules, words] = [("aff"), ("dic")].map(|end| folder.join(format!("{lang}.{end}")));
        if !plain || !rules.is_file() || !words.is_file() {
            return None;
        }
        let list = Arc::new(OnceLock::new());
        let slot = list.clone();
        let load = move || {
            let read = |path| fs::read_to_string(path).ok();
            let loaded = read(rules).zip(read(words));
            // A damaged file is the same as none.
            let _ = slot.set(loaded.and_then(|(r, w)| spellbook::Dictionary::new(&r, &w).ok()));
        };
        if wait {
            load();
            list.get()?.as_ref()?;
        } else {
            std::thread::spawn(load);
        }
        Some(Self(list))
    }

    fn loaded(&self) -> Option<&spellbook::Dictionary> {
        self.0.get()?.as_ref()
    }
}

impl Dictionary for FileList {
    fn knows(&self, word: &str) -> bool {
        self.loaded().is_none_or(|list| list.check(word))
    }

    fn suggest(&self, word: &str) -> Option<String> {
        let mut found = Vec::new();
        self.loaded()?.suggest(word, &mut found);
        found.into_iter().next()
    }
}
