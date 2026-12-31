//! Tells the person when LexiDrift has to stop. Without this the window would just be gone, or never come.

use lexidrift_i18n::{AUTO, Translator, id};
use std::path::PathBuf;
use std::{fs, panic, thread};

/// The report of the last time, in the data folder. It holds what went wrong, and nothing that was typed.
const FILE: &str = "last-problem.txt";

/// From here on, a crash of the window is told too. Other parts, such as the voice, may fail without ending the app.
pub fn watch(folder: PathBuf) {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |crash| {
        usual(crash);
        if thread::current().name() == Some("main") {
            tell(Some(&folder), &crash.to_string());
        }
    }));
}

/// Writes the report and shows a message, in the language of Windows: the settings may be what failed.
pub fn tell(folder: Option<&PathBuf>, details: &str) {
    let file = folder.map(|folder| folder.join(FILE));
    let written = file.filter(|file| fs::write(file, report(details)).is_ok());
    let place = written.map(|file| format!("\n\n{}", file.display())).unwrap_or_default();
    let words = Translator::new(AUTO);
    show(&format!("{}{place}", words.fill(id::NOTICE_STOPPED, &[("details", &details)])));
}

fn report(details: &str) -> String {
    let (version, system, chip) = (env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
    format!("LexiDrift {version}, {system} {chip}\n{details}\n")
}

#[cfg(windows)]
fn show(text: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_SETFOREGROUND, MessageBoxW};
    use windows::core::{HSTRING, w};
    // SAFETY: a plain call; the text outlives it.
    unsafe { MessageBoxW(None, &HSTRING::from(text), w!("LexiDrift"), MB_ICONERROR | MB_SETFOREGROUND) };
}

/// Elsewhere programs tell it where they were started.
#[cfg(not(windows))]
fn show(text: &str) {
    eprintln!("{text}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_names_the_version_and_the_problem() {
        let text = report("no window");
        assert!(text.starts_with(&format!("LexiDrift {}", env!("CARGO_PKG_VERSION"))));
        assert!(text.ends_with("\nno window\n"));
    }
}
