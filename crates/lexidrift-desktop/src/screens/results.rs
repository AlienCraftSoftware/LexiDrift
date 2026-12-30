//! The gauges, right after a round.

use super::report::kind_name;
use crate::app::{App, Message, ReportScreen, RoundScore, Show};
use crate::ui::Gauge;
use iced::widget::{column, row, scrollable};
use iced::{Center, Element};
use lexidrift_core::score::{Place, Score};
use lexidrift_i18n::{Translator, id};

pub fn view<'a>(app: &'a App, screen: &'a ReportScreen) -> Element<'a, Message> {
    let ui = app.ui();
    let words = ui.words;
    let round = &screen.round;
    let report = Message::Show(Show::Report { round: round.id, from_list: false });
    let content = column![
        ui.text(words.text(id::RESULTS_DONE), 40.0, ui.tokens.good),
        ui.body(words.fill(id::RESULTS_TOTAL, &[("round", &screen.number)])),
        row(gauges(words, round).map(|g| ui.gauge(g))).spacing(16),
        ui.small(words.fill(id::RESULTS_COMPARED, &[("kind", &kind_name(app, &round.kind))])),
        row![
            ui.main_button(words.text(id::RESULTS_NEXT), Message::Start),
            ui.button(words.text(id::RESULTS_SEE_REPORT), report).padding([16, 24]),
            ui.button(words.text(id::COMMON_HOME), Message::Home).padding([16, 24]),
            ui.body(words.text(id::RESULTS_KEYS)),
        ]
        .spacing(16)
        .align_y(Center)
        .wrap(),
    ];
    scrollable(content.spacing(20)).spacing(8).into()
}

/// Right first time, speed, and mistakes fixed.
pub fn gauges(words: Translator, round: &RoundScore) -> [Gauge<'static>; 3] {
    let (score, places) = (&round.score, &round.places);
    let right = Gauge {
        name: words.text(id::RESULTS_GAUGE_RIGHT),
        value: words.percent(score.right),
        full: score.right as f32 / 100.0,
        note: note(words, places.right, |best| words.percent(best)),
        star: places.right == Place::NewBest,
    };
    [right, speed(words, score.speed.unwrap_or(0.0), places.speed), fixed(words, score)]
}

/// Full at the person's own best, because there is no right speed.
fn speed(words: Translator, speed: f64, place: Place) -> Gauge<'static> {
    let full = match place {
        Place::Below { best } if best > 0.0 => speed / best,
        _ if speed > 0.0 => 1.0,
        _ => 0.0,
    };
    Gauge {
        name: words.text(id::RESULTS_GAUGE_SPEED),
        value: words.number(speed, 0),
        full: full as f32,
        note: note(words, place, |best| words.number(best, 0)),
        star: place == Place::NewBest,
    }
}

fn fixed(words: Translator, score: &Score) -> Gauge<'static> {
    let name = words.text(id::RESULTS_GAUGE_FIXED);
    if score.mistakes == 0 {
        let note = Some(words.text(id::RESULTS_NO_MISTAKES).to_owned());
        return Gauge { name, value: words.number(0.0, 0), full: 1.0, note, star: false };
    }
    Gauge {
        name,
        value: words.fill(id::RESULTS_OF, &[("fixed", &score.fixed), ("mistakes", &score.mistakes)]),
        full: score.fixed as f32 / score.mistakes as f32,
        note: (score.fixed > 0).then(|| words.text(id::RESULTS_NICE_CATCH).to_owned()),
        star: false,
    }
}

fn note(words: Translator, place: Place, number: impl Fn(f64) -> String) -> Option<String> {
    Some(match place {
        Place::TooShort => return None,
        Place::First => words.text(id::RESULTS_FIRST).to_owned(),
        Place::NewBest => words.text(id::RESULTS_NEW_BEST).to_owned(),
        Place::Level => words.text(id::RESULTS_LEVEL).to_owned(),
        Place::Below { best } => words.fill(id::RESULTS_YOUR_BEST, &[("best", &number(best))]),
    })
}
