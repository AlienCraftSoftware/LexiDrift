//! Makes the package for the system it runs on, in `target`. It installs and publishes nothing.
//!
//! | System | Package | Needs |
//! |---|---|---|
//! | Windows | `.msi` | WiX 5 with its UI extension: <https://wixtoolset.org> |
//! | Linux | `.deb` | `dpkg-dev` |
//! | macOS | `.dmg` | Apple's command line tools |
//! | FreeBSD | `.pkg` | nothing more |
//!
//! `--no-voice` leaves reading out lines away.

mod build;
mod freebsd;
mod licences;
mod linux;
mod macos;
mod pictures;
mod windows;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

pub type Done<T = ()> = Result<T, Box<dyn Error>>;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAKER: &str = "AlienCraft Software";
pub const WEB: &str = "https://github.com/AlienCraftSoftware/LexiDrift";
pub const ABOUT: &str = "Typing practice that learns how you mistype";

/// Where everything is.
pub struct Job {
    pub root: PathBuf,
    /// Emptied files and folders of ours go here.
    pub work: PathBuf,
    /// The built program.
    pub built: PathBuf,
    pub licences: PathBuf,
}

impl Job {
    /// The finished package.
    pub fn package(&self, name: &str) -> PathBuf {
        self.root.join("target").join(name)
    }

    /// An empty folder to lay out the installed files in.
    pub fn layout(&self) -> Done<PathBuf> {
        let folder = self.work.join("layout");
        if folder.exists() {
            fs::remove_dir_all(&folder)?;
        }
        fs::create_dir_all(&folder)?;
        Ok(folder)
    }

    pub fn logo(&self, name: &str) -> PathBuf {
        self.root.join("docs/brand/logo/png").join(name)
    }
}

fn main() -> Done {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).ok_or("no main folder")?.to_owned();
    let work = root.join("target/installer");
    fs::create_dir_all(&work)?;
    let target = build::this_computer()?;
    let built = build::run(&root, &work, &target)?;
    let licences = work.join("THIRD_PARTY.txt");
    fs::write(&licences, licences::text(&root, &target)?)?;

    let job = Job { root, work, built, licences };
    let made = match env::consts::OS {
        "windows" => windows::package(&job)?,
        "linux" => linux::package(&job)?,
        "macos" => macos::package(&job)?,
        "freebsd" => freebsd::package(&job)?,
        other => return Err(format!("no package for {other} yet").into()),
    };
    println!("Made {}", made.display());
    Ok(())
}

pub fn run(command: &mut Command) -> Done {
    let name = command.get_program().to_string_lossy().into_owned();
    let status = command.status().map_err(|e| format!("{name} did not start: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{name} failed").into()) }
}

/// Runs it and gives back what it printed.
pub fn ask(command: &mut Command) -> Done<String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let done = command.output().map_err(|e| format!("{name} did not start: {e}"))?;
    if !done.status.success() {
        return Err(format!("{name}: {}", String::from_utf8_lossy(&done.stderr)).into());
    }
    Ok(String::from_utf8(done.stdout)?)
}

/// Copies to a path whose folders may not be there yet.
pub fn put(from: &Path, to: &Path) -> Done {
    fs::create_dir_all(to.parent().ok_or("no folder")?)?;
    fs::copy(from, to).map_err(|e| format!("{}: {e}", from.display()))?;
    Ok(())
}

pub fn put_text(text: &str, to: &Path) -> Done {
    fs::create_dir_all(to.parent().ok_or("no folder")?)?;
    Ok(fs::write(to, text)?)
}
