//! Puts the logo and the version into the program, where Windows shows them and installers compare them.

use std::path::Path;
use std::process::Command;

/// What the programs are made from. A change here that is not committed puts a `+` after the hash.
const SOURCES: [&str; 6] = ["Cargo.toml", "Cargo.lock", "crates", "drivers", "i18n", "ML/model/released"];
const ROOT: &str = "../..";
const ICON: &str = "../../docs/brand/logo/icons/app.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    println!(
        "cargo:rustc-env=LEXIDRIFT_VERSION={}{}",
        env!("CARGO_PKG_VERSION"),
        commit().unwrap_or_default()
    );
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon(ICON).set("ProductName", "LexiDrift").set("FileDescription", "LexiDrift");
        resource.compile().expect("the Windows SDK puts the logo in");
    }
}

/// The commit this is built from, such as ` (#b173041)`. `None` without git, as in a downloaded copy.
fn commit() -> Option<String> {
    // The log gets a line with every commit and switch.
    let log = git(&["rev-parse", "--git-path", "logs/HEAD"])?;
    let sources = SOURCES.iter().copied();
    for path in sources.chain([log.as_str()]).map(|path| Path::new(ROOT).join(path)).filter(|p| p.exists()) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let hash = git(&["rev-parse", "--short=7", "HEAD"])?;
    let changed = !git(&[&["status", "--porcelain", "--"], &SOURCES[..]].concat())?.is_empty();
    Some(format!(" (#{hash}{})", if changed { "+" } else { "" }))
}

fn git(args: &[&str]) -> Option<String> {
    let done = Command::new("git").current_dir(ROOT).args(args).output().ok()?;
    done.status.success().then(|| String::from_utf8_lossy(&done.stdout).trim().to_owned())
}
