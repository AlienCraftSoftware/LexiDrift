//! The `.deb`, for Debian, Ubuntu and their relatives.

use crate::{ABOUT, Done, Job, MAKER, VERSION, WEB, ask, put, put_text, run};
use std::env::consts::ARCH;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Opened while running, so `dpkg-shlibdeps` cannot see that they are needed.
const OPENED_LATER: &str =
    "libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2";

/// Program, start menu entry, logo and licences, as Linux and FreeBSD both want them below `prefix`.
pub fn lay_out(job: &Job, prefix: &Path) -> Done {
    put(&job.built.join("lexidrift"), &prefix.join("bin/lexidrift"))?;
    put(
        &job.root.join("install/linux/lexidrift.desktop"),
        &prefix.join("share/applications/lexidrift.desktop"),
    )?;
    put(&job.logo("logo-face-256.png"), &prefix.join("share/icons/hicolor/256x256/apps/lexidrift.png"))?;
    put(&job.licences, &prefix.join("share/doc/lexidrift/THIRD_PARTY.txt"))
}

pub fn package(job: &Job) -> Done<PathBuf> {
    let layout = job.layout()?;
    lay_out(job, &layout.join("usr"))?;
    let system = match ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => return Err(format!("no .deb for {other} yet").into()),
    };
    let needs = needs(job, &layout)?;
    let control = format!(
        "Package: lexidrift\nVersion: {VERSION}\nArchitecture: {system}\nMaintainer: {MAKER}\nSection: utils\n\
         Priority: optional\nHomepage: {WEB}\nDepends: {needs}, {OPENED_LATER}\n\
         Recommends: speech-dispatcher\nDescription: {ABOUT}\n"
    );
    put_text(&control, &layout.join("DEBIAN/control"))?;
    let made = job.package(&format!("lexidrift_{VERSION}_{system}.deb"));
    run(Command::new("dpkg-deb").args(["--root-owner-group", "--build"]).arg(&layout).arg(&made))?;
    Ok(made)
}

/// The packages that hold the libraries it was linked with.
fn needs(job: &Job, layout: &Path) -> Done<String> {
    let folder = job.work.join("needs");
    put_text("Source: lexidrift\n\nPackage: lexidrift\nArchitecture: any\n", &folder.join("debian/control"))?;
    let program = layout.join("usr/bin/lexidrift");
    let found = ask(Command::new("dpkg-shlibdeps").current_dir(&folder).arg("-O").arg(program))?;
    let found = found.lines().find_map(|line| line.strip_prefix("shlibs:Depends="));
    Ok(found.ok_or("dpkg-shlibdeps found nothing")?.to_owned())
}
