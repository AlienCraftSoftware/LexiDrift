//! Turns `i18n/*.tsv` into Rust: a constant for each English text, and the list of languages.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

/// Texts for documents. A language does not need them for the app, and may have only them.
const DOCUMENT_TEXTS: [&str; 4] = ["language.", "product.", "readme.", "howto."];

fn main() {
    let folder = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../i18n");
    println!("cargo:rerun-if-changed={}", folder.display());
    let english = rows(&folder.join("en.tsv"));
    let app: Vec<_> = english.iter().filter(|(_, id, _)| !is_document_text(id)).collect();

    let mut code = String::from(
        "/// One constant for each row of `i18n/en.tsv`.\npub mod id {\nuse super::{Plural, Text};\n",
    );
    for (_, id, words) in &english {
        let name = id.replace('.', "_").to_uppercase();
        match words.split_once('|') {
            Some((one, other)) => {
                writeln!(code, "pub const {name}: Plural = Plural {{ one: {one:?}, other: {other:?} }};")
            }
            None => writeln!(code, "pub const {name}: Text = Text {{ id: {id:?}, english: {words:?} }};"),
        }
        .unwrap();
    }
    code.push_str("}\n");

    let (mut all, mut offered) = (String::new(), String::new());
    let mut files: Vec<_> = fs::read_dir(&folder).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    for file in files.iter().filter(|f| f.extension().is_some_and(|e| e == "tsv")) {
        let language = file.file_stem().unwrap().to_str().unwrap();
        if language == "en" {
            continue;
        }
        let path = file.canonicalize().unwrap();
        writeln!(all, "({language:?}, \"\", include_str!({path:?})),").unwrap();
        let has: BTreeSet<_> = rows(file).into_iter().map(|(_, key, _)| key).collect();
        // A plural is found by its English words, everything else by its id.
        if app.iter().all(|(_, id, words)| has.contains(if words.contains('|') { words } else { id })) {
            write!(offered, "{language:?}, ").unwrap();
        }
    }
    writeln!(code, "static CATALOGS: &craft_i18n::Embedded = &[\n{all}];").unwrap();
    writeln!(code, "/// Languages with every text the app shows.\nstatic FINISHED: &[&str] = &[{offered}];")
        .unwrap();
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalogs.rs"), code).unwrap();
}

fn is_document_text(id: &str) -> bool {
    DOCUMENT_TEXTS.iter().any(|start| id.starts_with(start))
}

/// Kind, key and words of each row.
fn rows(file: &Path) -> Vec<(String, String, String)> {
    let text = fs::read_to_string(file).unwrap();
    let rows = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    rows.map(|line| {
        let mut columns = line.split('\t').map(str::to_owned);
        match (columns.next(), columns.next(), columns.next(), columns.next()) {
            (Some(kind), Some(key), Some(words), None) => (kind, key, words),
            _ => panic!("{}: this row needs 3 columns with tabs between: {line}", file.display()),
        }
    })
    .collect()
}
