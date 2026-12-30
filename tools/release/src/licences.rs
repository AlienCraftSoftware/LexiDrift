//! The licences of every library inside the installed files. Most of them ask for their text to come along.

use crate::{Done, ask, build};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::Command;

const NAMES: [&str; 5] = ["license", "licence", "copying", "unlicense", "notice"];

pub fn text(root: &Path, target: &str) -> Done<String> {
    let mut tree = vec!["tree", "--locked", "-e", "normal", "--target", target];
    tree.extend(["--prefix", "none", "--no-dedupe", "-f", "{p}"]);
    tree.extend(build::choice());
    let used = cargo(root, &tree)?;
    let used: BTreeSet<&str> = used.lines().filter_map(|line| line.split(" (").next()).collect();
    let all = cargo(root, &["metadata", "--locked", "--format-version", "1", "--filter-platform", target])?;
    let all: Value = serde_json::from_str(&all)?;

    let mut out = fs::read_to_string(root.join("THIRD_PARTY.md"))?.replace("\r\n", "\n");
    out += "\n## Every library inside\n\n";
    // The same text is there many times. It is written once, under the names of all who use it.
    let mut texts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for package in all["packages"].as_array().ok_or("no packages")? {
        let field = |name: &str| package[name].as_str().unwrap_or_default();
        let name = format!("{} v{}", field("name"), field("version"));
        if package["source"].is_null() || !used.contains(name.as_str()) {
            continue;
        }
        writeln!(out, "- {name}, {}, {}", field("license"), field("repository"))?;
        let folder = Path::new(field("manifest_path")).parent().ok_or("no folder")?;
        for file in fs::read_dir(folder)? {
            let file = file?;
            let found = file.file_name().to_string_lossy().to_lowercase();
            if file.file_type()?.is_file() && NAMES.iter().any(|n| found.starts_with(n)) {
                let text = String::from_utf8_lossy(&fs::read(file.path())?).replace("\r\n", "\n");
                texts.entry(text.trim().to_owned()).or_default().push(name.clone());
            }
        }
    }
    for (text, names) in texts {
        write!(out, "\n{}\n{}\n\n{text}\n", "=".repeat(80), names.join(", "))?;
    }
    Ok(out)
}

fn cargo(root: &Path, args: &[&str]) -> Done<String> {
    ask(Command::new("cargo").current_dir(root).args(args))
}
