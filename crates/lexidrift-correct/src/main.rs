//! Corrects text with your own profile: `lexidrift-correct teh dog`, or from a file:
//! `lexidrift-correct < letter.txt > corrected.txt`
//!
//! The corrected text goes to standard output, and the list of changes to standard error.

use lexidrift_core::correct::Corrector;
use lexidrift_core::profile::Profile;
use std::io::{Read, Write};
use std::path::PathBuf;

const USAGE: &str = "Usage: lexidrift-correct [--profile <file>] [--layout <id>] [text]";

struct Options {
    profile: Option<PathBuf>,
    layout: String,
    text: String,
}

fn main() -> Result<(), String> {
    let options = options(std::env::args().skip(1))?;
    let path = match options.profile {
        Some(path) => path,
        None => std::env::home_dir().ok_or("no home folder found")?.join("LexiDrift").join("profile.json"),
    };
    let json = std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}. Open LexiDrift once to make it.", path.display()))?;
    let profile = Profile::parse(&json).map_err(|e| format!("{}: {e}", path.display()))?;
    let keyboard = profile
        .keyboards
        .iter()
        .find(|k| k.layout == options.layout)
        .ok_or_else(|| format!("{}: nothing for the keyboard {}", path.display(), options.layout))?;
    let dictionary = lexidrift_words::open(&keyboard.lang, &path.with_file_name("dictionaries"))
        .ok_or_else(|| format!("this computer has no word list for {}", keyboard.lang))?;

    let text = if options.text.is_empty() {
        let mut bytes = Vec::new();
        std::io::stdin().read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        String::from_utf8(bytes).map_err(|_| "the text must be saved as UTF-8")?
    } else {
        options.text + "\n"
    };
    let corrected = Corrector::new(keyboard, &*dictionary).text(&text);
    std::io::stdout().write_all(corrected.text.as_bytes()).map_err(|e| e.to_string())?;
    for (typed, word) in &corrected.changes {
        eprintln!("{typed} -> {word}");
    }
    eprintln!("Changed: {}", corrected.changes.len());
    Ok(())
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options { profile: None, layout: "en-us-qwerty".to_owned(), text: String::new() };
    let mut words = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--profile" => options.profile = Some(args.next().ok_or(USAGE)?.into()),
            "--layout" => options.layout = args.next().ok_or(USAGE)?,
            flag if flag.starts_with("--") => return Err(USAGE.to_owned()),
            _ => words.push(arg),
        }
    }
    options.text = words.join(" ");
    Ok(options)
}
