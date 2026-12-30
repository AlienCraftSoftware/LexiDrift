#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod outside;
mod screens;
mod speech;
mod store;
mod tray;
mod ui;

use app::App;
use iced::window;
use std::path::PathBuf;

/// The face alone, which stays clear at small sizes.
pub const LOGO: &[u8] = include_bytes!("../../../docs/brand/logo/png/logo-face-64.png");

const USAGE: &str = "Usage: lexidrift [--data <folder>]";

fn main() -> Result<(), String> {
    let dir = data_dir()?;
    if !outside::is_first(&dir) {
        return Ok(());
    }
    iced::application(move || (App::new(dir.clone()), App::ask_system_mode()), App::update, screens::view)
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

fn data_dir() -> Result<PathBuf, String> {
    let mut args = std::env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (None, ..) => {
            std::env::home_dir().map(|h| h.join("LexiDrift")).ok_or_else(|| "no home folder found".to_owned())
        }
        (Some(flag), Some(dir), None) if flag == "--data" => Ok(PathBuf::from(dir)),
        _ => Err(USAGE.to_owned()),
    }
}
