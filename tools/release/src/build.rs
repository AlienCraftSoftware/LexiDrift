//! Builds the program for others: nothing of this computer inside, and nothing missing on theirs.

use crate::{Done, ask, run as run_command};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const WINDOWS: bool = cfg!(windows);

/// What Rust calls this kind of computer.
pub fn this_computer() -> Done<String> {
    let about = ask(Command::new("rustc").arg("-vV"))?;
    let target = about.lines().find_map(|line| line.strip_prefix("host: ")).ok_or("rustc names no host")?;
    Ok(target.to_owned())
}

/// The parts of LexiDrift that go into the package.
pub fn parts() -> &'static [&'static str] {
    if WINDOWS { &["lexidrift-desktop", "lexidrift-windows"] } else { &["lexidrift-desktop"] }
}

/// The `tts` library does not know FreeBSD, and on Linux it needs `libspeechd-dev` to build.
fn voice() -> bool {
    !cfg!(target_os = "freebsd") && !env::args().any(|arg| arg == "--no-voice")
}

/// The options that choose what is inside.
pub fn choice() -> Vec<&'static str> {
    let mut args: Vec<_> = parts().iter().flat_map(|part| ["-p", part]).collect();
    if !voice() {
        args.push("--no-default-features");
    }
    args
}

/// Returns the folder with the built files.
pub fn run(root: &Path, work: &Path, target: &str) -> Done<PathBuf> {
    let private = private_folders(root)?;
    // On Windows the Microsoft runtime goes inside, because not every computer has it.
    let mut flags = if WINDOWS {
        vec!["-Ctarget-feature=+crt-static".to_owned(), "-Clink-arg=/PDBALTPATH:%_PDB%".to_owned()]
    } else {
        vec!["-Cstrip=symbols".to_owned()]
    };
    flags.extend(
        private.iter().map(|(folder, name)| format!("--remap-path-prefix={}={name}", folder.display())),
    );
    run_command(
        Command::new("cargo")
            .current_dir(root)
            .env("CARGO_ENCODED_RUSTFLAGS", flags.join("\x1f"))
            .args(["build", "--release", "--locked", "--target", target, "--target-dir"])
            .arg(work)
            .args(choice()),
    )?;
    let built = work.join(target).join("release");
    let files: &[&str] = if WINDOWS { &["lexidrift.exe", "lexidrift_keyboard.dll"] } else { &["lexidrift"] };
    for file in files {
        check(&built.join(file), &private)?;
    }
    Ok(built)
}

/// Folders of this computer that must not end up in a file for others, and what stands there instead.
fn private_folders(root: &Path) -> Done<Vec<(PathBuf, &'static str)>> {
    let home = env::home_dir().ok_or("no home folder")?;
    let cargo = env::var_os("CARGO_HOME").map_or_else(|| home.join(".cargo"), PathBuf::from);
    // The last one that fits is used, so the widest comes first.
    Ok(vec![(home, "home"), (cargo, "cargo"), (root.to_path_buf(), "lexidrift")])
}

fn check(file: &Path, private: &[(PathBuf, &str)]) -> Done {
    let bytes = fs::read(file)?;
    // Text inside is stored with one or with two bytes a letter.
    let text = String::from_utf8_lossy(&bytes).to_lowercase().replace('\\', "/");
    let wide = text.replace(['\0', '\u{fffd}'], "");
    for (folder, _) in private {
        // With what follows it, because a home folder can be as short as `/root`.
        let folder = format!("{}/", folder.display()).to_lowercase().replace('\\', "/");
        if text.contains(&folder) || wide.contains(&folder) {
            return Err(format!("{} holds a folder name of this computer: {folder}", file.display()).into());
        }
    }
    if WINDOWS && text.contains("vcruntime140") {
        return Err(format!("{} needs the Microsoft runtime", file.display()).into());
    }
    Ok(())
}
