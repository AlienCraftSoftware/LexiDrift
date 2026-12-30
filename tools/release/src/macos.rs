//! The `.dmg`, with the app and a link to the Applications folder to drag it to.

use crate::{Done, Job, VERSION, put, put_text, run};
use std::env::consts::ARCH;
use std::path::PathBuf;
use std::process::Command;

/// Name in the icon file, and the logo in that size.
const ICONS: [(&str, &str); 7] = [
    ("icon_16x16.png", "logo-face-16.png"),
    ("icon_16x16@2x.png", "logo-face-32.png"),
    ("icon_32x32.png", "logo-face-32.png"),
    ("icon_128x128.png", "logo-128.png"),
    ("icon_256x256.png", "logo-256.png"),
    ("icon_512x512.png", "logo-512.png"),
    ("icon_512x512@2x.png", "logo-1024.png"),
];

pub fn package(job: &Job) -> Done<PathBuf> {
    let layout = job.layout()?;
    let app = layout.join("LexiDrift.app");
    let inside = app.join("Contents");
    put(&job.built.join("lexidrift"), &inside.join("MacOS/lexidrift"))?;
    put(&job.licences, &inside.join("Resources/THIRD_PARTY.txt"))?;
    let about = std::fs::read_to_string(job.root.join("install/macos/Info.plist"))?;
    put_text(&about.replace("{version}", VERSION), &inside.join("Info.plist"))?;

    let icons = job.work.join("lexidrift.iconset");
    for (name, logo) in ICONS {
        put(&job.logo(logo), &icons.join(name))?;
    }
    let icon = inside.join("Resources/lexidrift.icns");
    run(Command::new("iconutil").args(["--convert", "icns", "--output"]).arg(icon).arg(&icons))?;

    // Not signed by a known maker, only sealed: Apple's own processors start nothing without a seal.
    run(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app))?;
    run(Command::new("ln").args(["-s", "/Applications"]).arg(layout.join("Applications")))?;
    let made = job.package(&format!("LexiDrift-{VERSION}-macos-{ARCH}.dmg"));
    run(Command::new("hdiutil")
        .args(["create", "-ov", "-format", "UDZO", "-volname", "LexiDrift", "-srcfolder"])
        .arg(&layout)
        .arg(&made))?;
    Ok(made)
}
