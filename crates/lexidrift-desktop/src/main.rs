#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Some parts are only used by the icon by the clock, the system keyboard or the voice.
#![cfg_attr(not(all(windows, feature = "voice")), allow(dead_code))]

mod app;
mod outside;
mod print;
mod screens;
mod speech;
mod store;
mod tray;
mod ui;

use app::{App, Message, Place};
use iced::{Task, window};
use outside::trouble;
use std::ffi::OsString;
use std::path::PathBuf;

/// The face alone, which stays clear at small sizes.
pub const LOGO: &[u8] = include_bytes!("../../../docs/brand/logo/png/logo-face-64.png");

/// The name, the version and the commit it was built from: `LexiDrift 0.0.2 (#b173041)`.
pub const BUILD: &str = concat!("LexiDrift ", env!("LEXIDRIFT_VERSION"));

/// The system keyboard and the icon by the clock are for Windows only so far.
pub const HAS_KEYBOARD: bool = cfg!(windows);

const USAGE: &str = "Usage: lexidrift [--data <folder>] [--playground]";

fn main() -> Result<(), String> {
    let mut folder = None;
    start(&mut folder).inspect_err(|e| trouble::tell(folder.as_ref(), e))
}

/// Notes the data folder as soon as it is known, for a report when something goes wrong.
fn start(folder: &mut Option<PathBuf>) -> Result<(), String> {
    let Args { data, place } = Args::read(std::env::args_os().skip(1))?;
    let dir = data.map_or_else(home_dir, Ok)?;
    *folder = Some(dir.clone());
    trouble::watch(dir.clone());
    if !outside::is_first(&dir, place) {
        return Ok(());
    }
    let start = move || {
        let mut app = App::new(dir.clone());
        let open = place.map_or_else(Task::none, |place| app.update(Message::Go(place)));
        (app, Task::batch([App::ask_system_mode(), open]))
    };
    iced::application(start, App::update, screens::view)
        .title("LexiDrift")
        .subscription(App::subscription)
        .theme(App::theme)
        .window(window::Settings {
            size: iced::Size::new(1000.0, 760.0),
            min_size: Some(iced::Size::new(720.0, 480.0)),
            decorations: false, // The header has the window's buttons.
            icon: window_icon(),
            exit_on_close_request: false, // It may stay by the clock.
            ..window::Settings::default()
        })
        .run()
        .map_err(|e| e.to_string())
}

/// For the taskbar.
fn window_icon() -> Option<window::Icon> {
    let logo = image::load_from_memory(LOGO).ok()?.into_rgba8();
    let (width, height) = logo.dimensions();
    window::icon::from_rgba(logo.into_raw(), width, height).ok()
}

/// What was asked for on the command line.
#[derive(Debug, Default, PartialEq)]
struct Args {
    data: Option<PathBuf>,
    place: Option<Place>,
}

impl Args {
    fn read(mut args: impl Iterator<Item = OsString>) -> Result<Self, String> {
        let mut read = Self::default();
        while let Some(arg) = args.next() {
            if arg == "--data" {
                read.data = Some(args.next().ok_or(USAGE)?.into());
            } else if arg == "--playground" {
                read.place = Some(Place::Pad);
            } else {
                return Err(USAGE.to_owned());
            }
        }
        Ok(read)
    }
}

fn home_dir() -> Result<PathBuf, String> {
    std::env::home_dir().map(|h| h.join("LexiDrift")).ok_or_else(|| "no home folder found".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(args: &[&str]) -> Result<Args, String> {
        Args::read(args.iter().map(OsString::from))
    }

    #[test]
    fn the_command_line_is_read_in_any_order() {
        let both = Args { data: Some("x".into()), place: Some(Place::Pad) };
        assert_eq!(read(&[]), Ok(Args::default()));
        assert_eq!(read(&["--playground"]), Ok(Args { data: None, place: Some(Place::Pad) }));
        assert_eq!(read(&["--data", "x", "--playground"]).as_ref(), Ok(&both));
        assert_eq!(read(&["--playground", "--data", "x"]).as_ref(), Ok(&both));
        assert!(read(&["--data"]).is_err() && read(&["--other"]).is_err());
    }
}
