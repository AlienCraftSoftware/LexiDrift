//! What the app is doing right now, and what each message changes.

mod frame;
mod go;
mod keys;
mod map;
mod model;
mod pad;
mod print;
mod profile;
mod reports;
mod rounds;
mod system_keyboard;

pub use frame::{Frame, Menu};
pub use go::Place;
pub use map::MapScreen;
pub use pad::{Did, PAD, PadChange, PadLine, PadScreen};
pub use reports::{Everyday, PAGE, ReportScreen, ReportsScreen, RoundId, RoundScore, Show};
pub use rounds::Round;
pub use system_keyboard::{KeyboardChange, KeyboardScreen};

use crate::outside;
use crate::print::pdf::Saved;
use crate::speech::Speech;
use crate::store::{SessionFile, Settings, Store};
use crate::tray::Tray;
use crate::ui::{Ui, mode_of};
use iced::{Event, Subscription, Task, theme, window};
use lexidrift_core::analyze::{Analysis, analyze};
use lexidrift_core::layout::Layout;
use lexidrift_core::map::Entry;
use lexidrift_core::profile::KeyboardProfile;
use lexidrift_core::record::{Cue, Source, Trial};
use lexidrift_core::rng::Rng;
use lexidrift_core::speed::Part;
use lexidrift_core::theme::{Accent, Mode, ModeChoice, Theme};
use lexidrift_i18n::{Text, Translator, id};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone)]
pub enum Message {
    /// Timed on arrival, before any drawing can delay it.
    Event(Instant, Event),
    Start,
    Home,
    Map(Period),
    /// Gauges and reports.
    Show(Show),
    /// Save the report on the screen as a PDF.
    Print,
    Printed(Result<Saved, String>),
    Set(Setting),
    /// Open this menu, or close it.
    Menu(Menu),
    Frame(Frame),
    OpenKeyboard,
    Keyboard(KeyboardChange),
    OpenPad,
    Pad(PadChange),
    ShowWindow,
    /// Show the window with this screen.
    Go(Place),
    Quit,
    PasteBook,
    Pasted(Option<String>),
    /// The computer went light or dark.
    SystemMode(theme::Mode),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    AllTime,
    LastSession,
}

#[derive(Debug, Clone)]
pub enum Setting {
    Layout(String),
    Source(Option<Source>),
    Cue(Option<Cue>),
    VoiceSpeed(f32),
    TextSize(f32),
    Mode(ModeChoice),
    Accent(Accent),
    Language(String),
    CloseToTray(bool),
}

pub struct App {
    pub store: Option<Store>,
    pub settings: Settings,
    pub layouts: Vec<Layout>,
    pub speech: Speech,
    pub screen: Screen,
    pub menu: Option<Menu>,
    /// The window is maximized.
    pub fills_screen: bool,
    /// Something the user should know, in plain words.
    pub notice: Option<String>,
    pub done: Vec<Done>,
    /// A PDF is being made.
    pub printing: bool,
    /// What the corrector knows, for each keyboard used.
    pub keyboards: Vec<KeyboardProfile>,
    word_lists: profile::WordLists,
    tray: Option<Tray>,
    /// `None` while it is switched off.
    model: Option<model::Running>,
    session: Option<SessionFile>,
    /// When the app was started. Names this session until it is loaded again.
    session_id: u64,
    rounds_done: u32,
    rng: Rng,
    caps: bool,
    system_mode: Mode,
}

pub enum Screen {
    Home,
    Typing(Box<Round>),
    /// The gauges after a round.
    Results(Box<ReportScreen>),
    Report(Box<ReportScreen>),
    Reports(ReportsScreen),
    Map(Box<MapScreen>),
    Keyboard(KeyboardScreen),
    Pad(Box<PadScreen>),
}

/// A finished line with its measurements.
#[derive(Clone)]
pub struct Done {
    pub round: RoundId,
    pub trial: Trial,
    pub analysis: Analysis,
}

impl Done {
    pub fn entry(&self) -> Entry<'_> {
        let (session, round) = self.round;
        Entry { session, round, trial: &self.trial, analysis: &self.analysis }
    }
}

impl App {
    pub fn new(dir: PathBuf) -> Self {
        let started = Instant::now();
        let mut notices = Vec::new();
        let folder = dir.clone();
        let store = Store::open(dir).map_err(|e| notices.push((id::NOTICE_CANNOT_SAVE, e))).ok();
        let settings = store.as_ref().and_then(|s| {
            s.load_settings().unwrap_or_else(|e| {
                notices.push((id::NOTICE_SETTINGS_UNREAD, e));
                None
            })
        });
        let layouts = Layout::built_in();
        let mut done = Vec::new();
        if let Some(store) = &store {
            let (sessions, problems) = store.load_sessions();
            notices.extend(problems.into_iter().map(|p| (id::NOTICE_SESSION_UNREAD, p)));
            for session in sessions {
                for trial in session.trials {
                    let Some(layout) = layouts.iter().find(|l| l.id == trial.layout) else { continue };
                    let round = (session.header.started_ms, trial.round);
                    done.push(Done { round, analysis: analyze(&trial, layout), trial });
                }
            }
        }
        let speech = Speech::start();
        if let Err(e) = &speech.languages {
            notices.push((id::NOTICE_NO_VOICE, e.clone()));
        }
        let mut settings = settings.unwrap_or_default();
        if !layouts.iter().any(|l| l.id == settings.layout) {
            settings.layout = layouts[0].id.clone();
        }
        let words = Translator::new(&settings.language);
        let notices: Vec<_> =
            notices.iter().map(|(text, details)| words.fill(*text, &[("details", details)])).collect();
        let mut app = Self {
            word_lists: profile::word_lists(&layouts, &folder),
            keyboards: Vec::new(),
            tray: None,
            model: None,
            store,
            settings,
            layouts,
            speech,
            screen: Screen::Home,
            menu: None,
            fills_screen: false,
            notice: (!notices.is_empty()).then(|| notices.join("\n")),
            done,
            printing: false,
            session: None,
            session_id: now_ms(),
            rounds_done: 0,
            rng: Rng::new(now_ms()),
            caps: false,
            system_mode: Mode::Light,
        };
        app.learn();
        app.update_model();
        app.update_tray();
        app.time(Part::Start, started);
        app
    }

    pub fn layout(&self) -> &Layout {
        self.layouts.iter().find(|l| l.id == self.settings.layout).expect("settings name a known layout")
    }

    /// The colour mode in use, whether chosen here or followed from the computer.
    pub fn mode(&self) -> Mode {
        self.settings.mode.resolve(self.system_mode)
    }

    pub fn words(&self) -> Translator {
        Translator::new(&self.settings.language)
    }

    /// A notice about something that went wrong. The details come from Windows, in its language.
    fn problem(&self, text: Text, details: &str) -> Option<String> {
        Some(self.words().fill(text, &[("details", &details)]))
    }

    pub fn ui(&self) -> Ui {
        Ui::new(Theme { mode: self.mode(), accent: self.settings.accent }, self.words())
    }

    pub fn theme(&self) -> iced::Theme {
        self.ui().window_theme()
    }

    /// Asks the computer for its mode. Later changes arrive through the subscription.
    pub fn ask_system_mode() -> Task<Message> {
        iced::system::theme().map(Message::SystemMode)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let input = iced::event::listen_with(|event, _, _| match event {
            Event::Keyboard(_) | Event::Window(window::Event::Unfocused) => {
                Some(Message::Event(Instant::now(), event))
            }
            _ => None,
        });
        Subscription::batch([
            input,
            Self::frame_events(),
            outside::messages(),
            iced::system::theme_changes().map(Message::SystemMode),
        ])
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Event(at, Event::Keyboard(event)) => self.keyboard(at, event),
            Message::Event(..) => {
                if let Screen::Typing(round) = &mut self.screen {
                    round.paused = true;
                    self.speech.stop();
                }
            }
            Message::Start => self.start_round(),
            Message::Home => self.screen = Screen::Home,
            Message::Map(period) => self.show_map(period),
            Message::Show(show) => self.show(show),
            Message::Print => return self.print(),
            Message::Printed(result) => self.printed(result),
            Message::OpenKeyboard => self.open_keyboard(),
            Message::Keyboard(change) => self.change_keyboard(change),
            Message::OpenPad => return self.open_pad(),
            Message::Pad(change) => return self.change_pad(change),
            Message::ShowWindow => return Self::show_window(),
            Message::Go(place) => return self.go(place),
            Message::Quit => return self.quit(),
            Message::Menu(menu) => self.toggle_menu(menu),
            Message::Frame(frame) => return self.frame(frame),
            Message::Set(setting) => {
                match setting {
                    Setting::Layout(id) => self.settings.layout = id,
                    Setting::Source(source) => self.settings.source = source,
                    Setting::Cue(cue) => self.settings.cue = cue,
                    Setting::VoiceSpeed(speed) => self.settings.voice_speed = speed,
                    Setting::TextSize(size) => self.settings.text_size = size,
                    Setting::Mode(mode) => self.settings.mode = mode,
                    Setting::Accent(accent) => self.settings.accent = accent,
                    Setting::Language(language) => {
                        self.settings.language = language;
                        self.menu = None;
                        self.update_tray();
                    }
                    Setting::CloseToTray(on) => {
                        self.settings.close_to_tray = on;
                        self.update_tray();
                    }
                }
                self.save_settings();
            }
            Message::SystemMode(mode) => self.system_mode = mode_of(mode),
            Message::PasteBook => return iced::clipboard::read().map(Message::Pasted),
            Message::Pasted(text) => self.add_book(&text.unwrap_or_default()),
        }
        if let Some(error) = self.speech.take_error() {
            self.notice = self.problem(id::NOTICE_VOICE_FAILED, &error);
        }
        Task::none()
    }

    fn save_settings(&mut self) {
        if let Some(Err(e)) = self.store.as_ref().map(|s| s.save_settings(&self.settings)) {
            self.notice = self.problem(id::NOTICE_SETTINGS_UNSAVED, &e);
        }
    }
}

fn micros(from: Instant, to: Instant) -> u64 {
    to.saturating_duration_since(from).as_micros() as u64
}

pub fn now_ms() -> u64 {
    jiff::Timestamp::now().as_millisecond().unsigned_abs()
}

#[cfg(test)]
mod tests;

/// Today where the person is, such as `2026-12-29`.
fn today() -> String {
    jiff::Zoned::now().date().to_string()
}
