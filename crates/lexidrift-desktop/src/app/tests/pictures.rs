//! The pictures of the how-to, drawn from the real screens with made-up typing. The test fails when a screen
//! no longer looks like its picture. To take them again (PowerShell):
//!
//! `$env:TAKE_PICTURES=1; cargo test -p lexidrift-desktop pictures; $env:TAKE_PICTURES=$null`

use super::*;
use image::{RgbImage, imageops};
use lexidrift_core::correct::Dictionary;
use lexidrift_core::score::Place;
use lexidrift_core::speed::{Part, Speed};
use lexidrift_core::usage::Counts;
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::path::Path;
use std::time::Duration;

#[path = "../../../../lexidrift-core/tests/typist/mod.rs"]
mod typist;
use typist::{Habits, session};

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/howto/images");
const WIDTH: u32 = 800;
/// When the made-up rounds were typed.
const FIRST_DAY: u64 = 1_798_000_000_000;
const DAY: u64 = 86_400_000;
const COLOURS: usize = 256;
const EXACT: usize = 48;
/// Squared distance.
const SAME_SHADE: u32 = 150;
/// Another version of Windows may draw an edge of a letter a little differently.
const FEW_PIXELS: usize = 20;
const CLEARLY: u8 = 48;

struct Picture {
    name: &'static str,
    lang: &'static str,
    /// Of the window, 1000 wide.
    height: f32,
    show: fn(&mut App),
}

const PICTURES: [Picture; 15] = [
    Picture { name: "home", lang: "en", height: 760.0, show: |_| {} },
    Picture { name: "home-ar", lang: "ar", height: 760.0, show: |_| {} },
    Picture { name: "gauges", lang: "en", height: 620.0, show: gauges },
    Picture { name: "gauges-ar", lang: "ar", height: 620.0, show: gauges },
    Picture { name: "report", lang: "en", height: 1240.0, show: report },
    Picture { name: "report-ar", lang: "ar", height: 1240.0, show: report },
    Picture { name: "reports", lang: "en", height: 900.0, show: reports },
    Picture { name: "reports-ar", lang: "ar", height: 900.0, show: reports },
    Picture { name: "map", lang: "en", height: 860.0, show: map },
    Picture { name: "map-ar", lang: "ar", height: 860.0, show: map },
    Picture { name: "contrast", lang: "en", height: 760.0, show: contrast },
    Picture { name: "keyboard", lang: "en", height: 1580.0, show: options },
    Picture { name: "keyboard-ar", lang: "ar", height: 1580.0, show: options },
    Picture { name: "pad", lang: "en", height: 760.0, show: |app| pad(app, "teh hoe recieve ") },
    Picture {
        name: "pad-ar", lang: "ar", height: 760.0, show: |app| pad(app, "هدا كتاب مدرصة ")
    },
];

/// The newest round that set a best, so the star shows.
fn gauges(app: &mut App) {
    let _ = app.update(Message::Show(Show::All(PAGE)));
    let Screen::Reports(list) = &app.screen else { panic!("the list should be open") };
    let best = list.rounds.iter().find(|r| r.places.speed == Place::NewBest).unwrap_or(&list.rounds[0]).id;
    // The made-up typist never goes back, so let them notice most of these mistakes.
    let lines = app.done.iter_mut().filter(|d| d.round == best);
    for (i, mistake) in lines.flat_map(|d| &mut d.analysis.mistakes).enumerate() {
        mistake.corrected = i % 3 != 2;
    }
    let _ = app.update(Message::Show(Show::Gauges(best)));
}

fn report(app: &mut App) {
    gauges(app);
    let Screen::Results(screen) = &app.screen else { panic!("the gauges should be open") };
    let round = screen.round.id;
    let _ = app.update(Message::Show(Show::Report { round, from_list: false }));
}

/// Everyday typing above the rounds, with made-up numbers.
fn reports(app: &mut App) {
    let counts = Counts {
        words: 640,
        characters: 3_380,
        typing_ms: 1_100_000,
        misspelled: 31,
        fixed_by_you: 12,
        fixed_by_keyboard: 9,
        suggestions_taken: 4,
        taken_back: 1,
    };
    let _ = app.update(Message::Show(Show::All(PAGE)));
    let Screen::Reports(list) = &mut app.screen else { panic!("the list should be open") };
    let mut total = counts;
    (0..4).for_each(|_| total += counts);
    let mut speed = Speed::default();
    for (part, ms, times) in [(Part::Keyboard, 3, 3_200), (Part::Asking, 2, 410), (Part::Model, 1, 410)] {
        (0..times).for_each(|i| speed.add("2026-12-29", part, Duration::from_millis(ms + i / 370)));
    }
    list.everyday = Some(Everyday { today: counts, total, speed, misspelled: vec![] });
}

fn map(app: &mut App) {
    let _ = app.update(Message::Map(Period::AllTime));
}

fn contrast(app: &mut App) {
    let _ = app.update(Message::Set(Setting::Mode(ModeChoice::Dark)));
    let _ = app.update(Message::Set(Setting::Accent(Accent::Contrast)));
}

fn options(app: &mut App) {
    let _ = app.update(Message::OpenKeyboard);
}

fn pad(app: &mut App, keys: &str) {
    options(app);
    let _ = app.update(Message::OpenPad);
    pad_types(app, keys);
}

/// The words of the practice texts, so that the pictures do not depend on the word lists of this computer.
struct Practice(BTreeSet<String>);

impl Practice {
    fn new(lang: &str) -> Self {
        let words = lexidrift_core::text::library(lang).unwrap().words;
        let more = ["dread", "dad", "hoe", "receive", "هذا", "كتاب", "مدرسة"].map(str::to_owned);
        Self(words.iter().map(|w| w.to_lowercase()).chain(more).collect())
    }
}

impl Dictionary for Practice {
    fn knows(&self, word: &str) -> bool {
        self.0.contains(word)
    }

    fn suggest(&self, word: &str) -> Option<String> {
        let pairs = [("recieve", "receive"), ("مدرصة", "مدرسة")];
        pairs.iter().find(|(typed, _)| *typed == word).map(|(_, word)| (*word).to_owned())
    }
}

fn take(picture: &Picture) -> RgbImage {
    let dir = std::env::temp_dir().join(format!("lexidrift-picture-{}-{}", picture.name, std::process::id()));
    let mut app = App::new(dir.clone());
    app.notice = None;
    app.speech.languages = Ok(vec!["en".to_owned(), "ar".to_owned()]);
    let layout = app.layouts.iter().find(|l| l.lang == picture.lang).unwrap().clone();
    app.word_lists.insert(layout.lang.clone(), Some(Box::new(Practice::new(&layout.lang))));
    for trial in session(&layout, &Habits::example(), 90, 1) {
        let round = (FIRST_DAY + DAY * u64::from(trial.round / 15), trial.round);
        app.done.push(Done { round, analysis: analyze(&trial, &layout), trial });
    }
    if picture.lang == "ar" {
        let mut noticed = Noticed::default();
        (1..=5).for_each(|day| noticed.add("ar", "هدا".to_owned(), "هذا".to_owned(), day));
        std::fs::write(dir.join("noticed.json"), serde_json::to_string(&noticed).unwrap()).unwrap();
    }
    app.learn();
    app.settings.layout = layout.id;
    for setting in [
        Setting::Language(picture.lang.to_owned()),
        Setting::Mode(ModeChoice::Light),
        Setting::Source(Some(Source::Words)),
        Setting::Cue(Some(Cue::See)),
    ] {
        let _ = app.update(Message::Set(setting));
    }
    (picture.show)(&mut app);
    // The home screen names the data folder, which holds the name of whoever takes the pictures.
    app.store = None;

    let size = iced::Size::new(1000.0, picture.height);
    let mut screen =
        iced_test::Simulator::with_size(iced::Settings::default(), size, crate::screens::view(&app));
    let shot = screen.snapshot(&app.theme()).unwrap();
    assert!(shot.matches_image(dir.join("shot")).unwrap(), "a new file");
    let file = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path());
    let file = file.into_iter().find(|f| f.extension().is_some_and(|e| e == "png")).unwrap();
    let full = image::open(file).unwrap().into_rgb8();
    drop(screen);
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
    let height = full.height() * WIDTH / full.width();
    imageops::resize(&full, WIDTH, height, imageops::FilterType::Triangle)
}

fn distance(a: [u8; 3], b: [u8; 3]) -> u32 {
    a.iter().zip(b).map(|(a, b)| u32::from(a.abs_diff(b)).pow(2)).sum()
}

/// Makes the file small. The most common colours stay exact. The rest are the soft edges of letters: they share
/// what is left of the palette, most common shades first.
fn reduce(picture: &RgbImage) -> (Vec<[u8; 3]>, Vec<u8>) {
    let mut counts: HashMap<[u8; 3], u32> = HashMap::new();
    picture.pixels().for_each(|p| *counts.entry(p.0).or_default() += 1);
    let mut colours: Vec<_> = counts.into_iter().collect();
    colours.sort_by_key(|(colour, count)| (std::cmp::Reverse(*count), *colour));
    let mut palette: Vec<[u8; 3]> = Vec::new();
    for (colour, _) in &colours {
        let new = palette.iter().all(|known| distance(*known, *colour) > SAME_SHADE);
        if palette.len() < COLOURS && (palette.len() < EXACT || new) {
            palette.push(*colour);
        }
    }
    let nearest: HashMap<[u8; 3], u8> = colours
        .iter()
        .map(|(colour, _)| {
            let index = (0..palette.len()).min_by_key(|&i| distance(palette[i], *colour)).unwrap();
            (*colour, index as u8)
        })
        .collect();
    let pixels = picture.pixels().map(|p| nearest[&p.0]).collect();
    (palette, pixels)
}

fn save(picture: &RgbImage, path: &Path) {
    let (palette, pixels) = reduce(picture);
    let file = std::io::BufWriter::new(File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, picture.width(), picture.height());
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_palette(palette.concat());
    encoder.set_compression(png::Compression::High);
    encoder.set_filter(png::Filter::NoFilter);
    encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
}

/// How many pixels are clearly different, or `None` when the picture is missing or has another size.
fn difference(path: &Path, now: &RgbImage) -> Option<usize> {
    let saved = image::open(path).ok()?.into_rgb8();
    let clearly =
        |a: &image::Rgb<u8>, b: &image::Rgb<u8>| a.0.iter().zip(b.0).any(|(a, b)| a.abs_diff(b) > CLEARLY);
    (saved.dimensions() == now.dimensions())
        .then(|| saved.pixels().zip(now.pixels()).filter(|(a, b)| clearly(a, b)).count())
}

#[test]
fn the_how_to_pictures_show_the_app_as_it_is() {
    let renew = std::env::var_os("TAKE_PICTURES").is_some();
    let old = std::thread::scope(|scope| {
        let work = PICTURES.iter().map(|picture| {
            scope.spawn(move || {
                let (path, now) = (Path::new(FOLDER).join(format!("{}.png", picture.name)), take(picture));
                if renew {
                    save(&now, &path);
                }
                let different = difference(&path, &now);
                (different.is_none_or(|n| n > FEW_PIXELS)).then(|| format!("{} {different:?}", picture.name))
            })
        });
        let work: Vec<_> = work.collect();
        work.into_iter().filter_map(|w| w.join().unwrap()).collect::<Vec<_>>()
    });
    assert!(
        old.is_empty(),
        "old pictures in docs/howto/images: {old:?}. Take them again, then look at them (PowerShell):\n\
         $env:TAKE_PICTURES=1; cargo test -p lexidrift-desktop pictures; $env:TAKE_PICTURES=$null"
    );
}
