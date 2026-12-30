//! The `.msi`. What it does is in `install/windows/lexidrift.wxs`.

use crate::{Done, Job, VERSION, pictures, run};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn package(job: &Job) -> Done<PathBuf> {
    pictures::write(job)?;
    let made = job.package(&format!("LexiDrift-{VERSION}-x64.msi"));
    let folder = |name: &str, path: &Path| format!("{name}={}", path.display());
    run(Command::new("wix")
        .arg("build")
        .arg(job.root.join("install/windows/lexidrift.wxs"))
        .args(["-arch", "x64", "-ext", "WixToolset.UI.wixext", "-pdbtype", "none"])
        .args(["-d", &format!("Version={VERSION}"), "-d", &folder("Root", &job.root)])
        .args(["-d", &folder("Work", &job.work), "-d", &folder("Built", &job.built)])
        .arg("-intermediatefolder")
        .arg(job.work.join("wix"))
        .arg("-out")
        .arg(&made))?;
    Ok(made)
}
