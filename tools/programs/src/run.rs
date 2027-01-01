//! The test, step by step.

use crate::film::Film;
use crate::keyboard::{Keyboards, would_fix};
use crate::keys;
use crate::notepad::Notepad;
use std::error::Error;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub type Done<T = ()> = Result<T, Box<dyn Error>>;

/// Fixed without a profile or ML, so it works on a new computer.
const TYPED: &str = "i stay becuase ";
const FIXED: &str = "i stay because ";
/// The results, in the folder the test is started from.
const FOLDER: &str = "lexidrift-tests";
/// How long a fix may take to show up in the text.
const PATIENCE: Duration = Duration::from_secs(3);
/// So that a person watching the film can read along.
const PAUSE: Duration = Duration::from_millis(1200);

/// What was found, for the screen and for `result.txt`.
#[derive(Default)]
struct Report(String);

impl Report {
    fn say(&mut self, line: impl AsRef<str>) {
        println!("{}", line.as_ref());
        let _ = writeln!(self.0, "{}", line.as_ref());
    }

    fn expect(&mut self, what: &str, expected: &str, found: &str) -> Done {
        if found == expected {
            self.say(format!("PASS  {what}: {found:?}"));
            return Ok(());
        }
        Err(format!("{what}: expected {expected:?}, found {found:?}").into())
    }
}

pub fn main() -> ExitCode {
    let check = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [only] if only == "--check" => true,
        _ => {
            eprintln!("Use it alone, or with --check to press no keys.");
            return ExitCode::FAILURE;
        }
    };
    let mut report = Report::default();
    let started = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let folder = PathBuf::from(FOLDER).join(format!("notepad-{started}"));
    let done = std::fs::create_dir_all(&folder)
        .map_err(Into::into)
        .and_then(|()| if check { look(&mut report, &folder) } else { test(&mut report, &folder) });
    match &done {
        Ok(()) if check => report.say("READY: everything but the keys works here."),
        Ok(()) => report.say("PASS: LexiDrift works in Notepad on this computer."),
        Err(why) => report.say(format!("FAIL  {why}")),
    }
    let _ = std::fs::write(folder.join("result.txt"), &report.0);
    println!("Saved in {}", std::path::absolute(&folder).unwrap_or(folder).display());
    if done.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Everything but the keys.
fn look(report: &mut Report, folder: &Path) -> Done {
    let keyboards = Keyboards::open()?;
    let installed = keyboards.is_installed();
    report.say(format!("LexiDrift keyboard installed: {}", if installed { "yes" } else { "no" }));
    let notepad = Notepad::open("hello from the test", false)?;
    let film = Film::of_window(notepad.window(), folder)?;
    let text = notepad.text();
    sleep(PAUSE);
    film.finish()?;
    notepad.close()?;
    report.expect("text read from Notepad", "hello from the test", &text?)?;
    report.say("PASS  film and picture saved");
    if !installed {
        return Err("LexiDrift is not installed here, so the whole test cannot run".into());
    }
    would_fix("notepad.exe")
}

fn test(report: &mut Report, folder: &Path) -> Done {
    let keyboards = Keyboards::open()?;
    if !keyboards.is_installed() {
        return Err("the LexiDrift keyboard is not installed on this computer".into());
    }
    would_fix("notepad.exe")?;
    Notepad::must_be_closed()?;
    println!("This types in Notepad and films the WHOLE SCREEN. Close anything private.");
    println!("Do not touch the mouse or keyboard until it says PASS or FAIL. Ctrl+C now stops it.");
    for left in (1..=8).rev() {
        print!("\rStarting in {left} ");
        std::io::stdout().flush()?;
        sleep(Duration::from_secs(1));
    }
    println!();
    let notepad = Notepad::open("", true)?;
    let film = Film::of_screen(folder);
    let typed = type_twice(report, &keyboards, &notepad);
    // Also after a failure: that is when the film is needed most.
    sleep(PAUSE);
    // The text is the test. Without a film it still counts.
    if let Err(why) = film.and_then(Film::finish) {
        report.say(format!("NOTE  no film: {why}"));
    }
    drop(keyboards);
    if typed.is_ok() {
        notepad.save()?;
        notepad.close()?;
    } else {
        println!("Notepad stays open, so you can look at it.");
    }
    typed
}

fn type_twice(report: &mut Report, keyboards: &Keyboards, notepad: &Notepad) -> Done {
    keyboards.choose_plain()?;
    sleep(PAUSE);
    keys::write(TYPED, notepad)?;
    sleep(PAUSE);
    let text = notepad.text()?;
    if text == FIXED {
        return Err(
            "the mistake was fixed with LexiDrift off. Turn off autocorrect in Notepad's settings".into()
        );
    }
    report.expect("plain keyboard leaves the mistake", TYPED, &text)?;

    keys::write("\n", notepad)?;
    keyboards.choose_lexidrift()?;
    wait_for_lexidrift(notepad)?;
    sleep(PAUSE);
    keys::write(TYPED, notepad)?;
    let wanted = format!("{TYPED}\n{FIXED}");
    report.expect("LexiDrift fixes it", &wanted, &wait_for(notepad, &wanted)?)?;
    sleep(PAUSE);

    keys::write("\u{8}", notepad)?;
    let wanted = format!("{TYPED}\n{TYPED}");
    report.expect("Backspace brings the typed word back", &wanted, &wait_for(notepad, &wanted)?)
}

/// The text once it is as wanted, or as it is when patience runs out.
fn wait_for(notepad: &Notepad, wanted: &str) -> Done<String> {
    let until = Instant::now() + PATIENCE;
    loop {
        let text = notepad.text()?;
        if text == wanted || Instant::now() > until {
            return Ok(text);
        }
        sleep(Duration::from_millis(50));
    }
}

/// Windows loads the keyboard into a program when it is chosen there, so that is the proof that it was.
fn wait_for_lexidrift(notepad: &Notepad) -> Done {
    let started = Instant::now();
    let mut asked = false;
    while !notepad.has_lexidrift() {
        if started.elapsed() > Duration::from_secs(40) {
            return Err("Notepad never loaded the LexiDrift keyboard".into());
        }
        if !asked && started.elapsed() > Duration::from_secs(5) {
            println!("Please help: click in Notepad, press Windows + Space and choose LexiDrift.");
            asked = true;
        }
        sleep(Duration::from_millis(200));
    }
    Ok(())
}
