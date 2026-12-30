//! Asks whether something is a word: first the computer's own spelling list, then a Hunspell list the
//! person added. Nothing leaves the computer.

mod hunspell;
#[cfg(windows)]
mod windows_list;

use hunspell::FileList;
use lexidrift_core::correct::Dictionary;
use std::path::Path;

/// The word list for a language code such as `en` or `pt-BR`, or `None` when there is none. `folder` holds
/// lists the person added.
pub fn open(lang: &str, folder: &Path) -> Option<Box<dyn Dictionary>> {
    find(lang, folder, true)
}

/// The same, but never keeps anyone waiting for a big list.
pub fn open_quickly(lang: &str, folder: &Path) -> Option<Box<dyn Dictionary>> {
    find(lang, folder, false)
}

fn find(lang: &str, folder: &Path, wait: bool) -> Option<Box<dyn Dictionary>> {
    #[cfg(windows)]
    if let Some(list) = windows_list::WindowsList::open(lang) {
        return Some(Box::new(list));
    }
    let short = lang.split('-').next().unwrap_or(lang);
    let list = FileList::open(lang, folder, wait).or_else(|| FileList::open(short, folder, wait))?;
    Some(Box::new(list))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs the English and Arabic spelling lists that Windows installs with those languages.
    #[test]
    #[cfg(windows)]
    fn knows_words_from_mistakes() {
        for (lang, real, wrong) in [("en", "straight", "teh"), ("ar", "مدرسة", "مدرسسة")] {
            let list = open(lang, Path::new("")).unwrap_or_else(|| panic!("no word list for {lang}"));
            assert!(list.knows(real), "{real}");
            assert!(!list.knows(wrong), "{wrong}");
            assert!(!list.knows(wrong), "the same answer the second time");
        }
        let english = open("en", Path::new("")).unwrap();
        assert_eq!(english.suggest("recieve").as_deref(), Some("receive"));
        assert_eq!(open("ar", Path::new("")).unwrap().suggest("مدرسسة").as_deref(), Some("مدرسة"));
    }

    /// A made-up language, so that Windows has no list for it.
    #[test]
    fn a_list_the_person_added_works_too() {
        let folder = std::env::temp_dir().join(format!("lexidrift-words-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        // One rule: words marked S may end in s.
        std::fs::write(
            folder.join("qqq.aff"),
            "SET UTF-8\nTRY esianrtolcdugmphbyfvkwz\nSFX S Y 1\nSFX S 0 s .\n",
        )
        .unwrap();
        std::fs::write(folder.join("qqq.dic"), "2\nбелка\nkitab/S\n").unwrap();
        let list = open("qqq-QQ", &folder).unwrap();
        assert!(list.knows("kitabs") && list.knows("белка") && !list.knows("kitba"));
        assert_eq!(list.suggest("kitba").as_deref(), Some("kitab"));

        let quick = open_quickly("qqq", &folder).unwrap();
        while quick.knows("kitba") {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(open("zzz", &folder).is_none());
        assert!(open("../qqq", &folder).is_none());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
