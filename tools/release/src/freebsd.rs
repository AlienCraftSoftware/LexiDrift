//! The `.pkg` for FreeBSD. Without a voice: see `build.rs`.

use crate::{ABOUT, Done, Job, MAKER, VERSION, WEB, linux, put_text, run};
use std::env::consts::ARCH;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

pub fn package(job: &Job) -> Done<PathBuf> {
    let layout = job.layout()?;
    linux::lay_out(job, &layout.join("usr/local"))?;
    let mut files = Vec::new();
    list(&layout.join("usr/local"), &mut files)?;
    let lines: Vec<_> = files.iter().filter_map(|f| f.strip_prefix(&layout).ok()).collect();
    let plist: String = lines.iter().map(|f| format!("/{}\n", f.display())).collect();
    put_text(&plist, &job.work.join("plist"))?;
    let manifest = format!(
        "name: lexidrift\nversion: \"{VERSION}\"\norigin: misc/lexidrift\nprefix: /usr/local\nwww: \"{WEB}\"\n\
         maintainer: \"{MAKER}\"\ncomment: \"{ABOUT}\"\ndesc: \"{ABOUT}. Needs libxkbcommon and a desktop.\"\n"
    );
    put_text(&manifest, &job.work.join("manifest"))?;
    run(Command::new("pkg")
        .args(["create", "-M"])
        .arg(job.work.join("manifest"))
        .arg("-p")
        .arg(job.work.join("plist"))
        .arg("-r")
        .arg(&layout)
        .arg("-o")
        .arg(&job.work))?;
    let made = job.package(&format!("lexidrift-{VERSION}-freebsd-{ARCH}.pkg"));
    fs::copy(job.work.join(format!("lexidrift-{VERSION}.pkg")), &made)?;
    Ok(made)
}

fn list(folder: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() { list(&path, files)? } else { files.push(path) }
    }
    Ok(())
}
