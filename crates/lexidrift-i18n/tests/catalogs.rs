//! Keeps the catalogs whole, and the app free of words that cannot be translated.

use lexidrift_i18n::{AUTO, Translator, id};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Language, then key, then words.
fn catalogs() -> BTreeMap<String, BTreeMap<String, String>> {
    let files = fs::read_dir(root().join("i18n")).unwrap().map(|f| f.unwrap().path());
    files
        .filter(|f| f.extension().is_some_and(|e| e == "tsv"))
        .map(|file| {
            let mut rows = BTreeMap::new();
            for line in fs::read_to_string(&file).unwrap().lines() {
                let columns: Vec<&str> = line.split('\t').collect();
                let twice = rows.insert(columns[1].to_owned(), columns[2].to_owned());
                assert!(twice.is_none(), "{}: {} is there twice", file.display(), columns[1]);
            }
            (file.file_stem().unwrap().to_str().unwrap().to_owned(), rows)
        })
        .collect()
}

fn places(words: &str) -> BTreeSet<&str> {
    words.split('{').skip(1).filter_map(|part| Some(part.split_once('}')?.0)).collect()
}

#[test]
fn every_translation_has_an_english_text_with_the_same_places() {
    let all = catalogs();
    let english = &all["en"];
    for (language, rows) in &all {
        for (key, words) in rows {
            let source =
                if key.contains('|') { english.values().find(|w| *w == key) } else { english.get(key) };
            let source = source.unwrap_or_else(|| panic!("{language}: {key} is not in en.tsv"));
            assert!(!words.is_empty(), "{language}: {key} is empty");
            for form in words.split('|') {
                assert_eq!(places(form), places(source), "{language}: {key}");
            }
        }
        for key in english
            .keys()
            .filter(|k| ["product.", "readme.", "howto."].iter().any(|part| k.starts_with(part)))
        {
            assert!(rows.contains_key(key), "{language}: {key} is missing");
        }
    }
}

/// A row with a mistake in it is left out, and English shows in its place without a word.
#[test]
fn no_row_is_left_out() {
    let all = catalogs();
    for t in Translator::for_documents().filter(|t| t.code() != "en") {
        let (_, rows) = all.iter().find(|(name, _)| name.eq_ignore_ascii_case(t.code())).unwrap();
        for (key, text) in
            [("howto.keyboard_install", id::HOWTO_KEYBOARD_INSTALL), ("howto.title", id::HOWTO_TITLE)]
        {
            assert_eq!(t.text(text), rows[key].replace("\\\\", "\\"), "{}", t.code());
        }
        for words in rows.values() {
            let plain = words.replace("\\\\", "").replace("\\n", "").replace("\\t", "");
            assert!(!plain.contains('\\'), "{}: write \\ as \\\\ in: {words}", t.code());
        }
    }
}

#[test]
fn the_app_offers_only_finished_languages_by_their_own_names() {
    let names: Vec<_> = Translator::for_app().map(|t| (t.code(), t.name())).collect();
    assert_eq!(
        names,
        [
            ("en", "English"),
            ("ar", "العربية"),
            ("de", "Deutsch"),
            ("es", "Español"),
            ("fr", "Français"),
            ("it", "Italiano"),
            ("pt-br", "Português (Brasil)"),
            ("tr", "Türkçe"),
        ]
    );
    assert_eq!(Translator::for_documents().count(), catalogs().len());
    assert_eq!(Translator::new("fi").code(), Translator::new(AUTO).code(), "Finnish is not finished");
    assert_eq!(Translator::new("ar").text(id::HOME_START), "ابدأ");
    assert!(Translator::new("ar").rtl());
}

/// Every Rust file of the app, without its tests.
fn app_code() -> Vec<(PathBuf, String)> {
    let mut folders = vec![root().join("crates/lexidrift-desktop/src")];
    let mut code = Vec::new();
    while let Some(folder) = folders.pop() {
        for path in fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()) {
            if path.is_dir() {
                if !path.ends_with("tests") {
                    folders.push(path);
                }
            } else if !path.ends_with("tests.rs") {
                let text = fs::read_to_string(&path).unwrap();
                code.push((path, text.split("#[cfg(test)]").next().unwrap().to_owned()));
            }
        }
    }
    code
}

#[test]
fn every_english_text_is_used() {
    let mut code: String = app_code().into_iter().map(|c| c.1).collect();
    code += &fs::read_to_string(root().join("crates/lexidrift-i18n/src/explain.rs")).unwrap();
    code += &fs::read_to_string(root().join("tools/readme/src/main.rs")).unwrap();
    let words: BTreeSet<&str> = code.split(|c: char| !c.is_alphanumeric() && c != '_').collect();
    for key in catalogs()["en"].keys().filter(|k| *k != "language.name") {
        let name = key.replace('.', "_").to_uppercase();
        assert!(words.contains(name.as_str()), "{key} is in en.tsv but nothing shows it");
    }
}

#[test]
fn screens_hold_no_words_of_their_own() {
    /// The product's name is the same in every language.
    const SAME_EVERYWHERE: [&str; 1] = ["LexiDrift"];
    for (path, code) in app_code() {
        let shown = ["screens", "app"].iter().any(|f| path.components().any(|c| c.as_os_str() == *f));
        for line in code.lines().map(str::trim).filter(|_| shown) {
            // Not shown to anyone: comments, broken promises in the code, and the text inside map.json.
            if line.starts_with("//") || line.contains(".expect(") || line.starts_with("about:") {
                continue;
            }
            for literal in line.split('"').skip(1).step_by(2).filter(|l| !SAME_EVERYWHERE.contains(l)) {
                let is_word = literal.starts_with(|c: char| c.is_ascii_uppercase()) && literal != "Key";
                let letters =
                    literal.split(' ').filter(|w| w.chars().all(char::is_alphabetic) && w.len() > 1);
                assert!(
                    !is_word && letters.count() < 2,
                    "{}: put this in i18n/en.tsv: {literal}",
                    path.display()
                );
            }
        }
    }
}
