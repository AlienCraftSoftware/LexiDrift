//! Reports on paper: a page with charts, always light, that `pdf` turns into a file.
//!
//! The page holds everything it needs and may load nothing, so no typing can leave with it.

mod appendix;
mod charts;
pub mod pdf;

use crate::app::{App, Done, ReportScreen, RoundScore};
use crate::screens::{TRIES_FOR_COLOUR, accuracy_line, gaps_line, gauges, kind_name, when};
use crate::ui::Gauge;
use charts::{Bar, Dot};
use lexidrift_core::analyze::correct_keys_per_second;
use lexidrift_core::layout::Layout;
use lexidrift_core::map::{MistakeMap, build};
use lexidrift_core::score::{Kind, Place};
use lexidrift_core::theme::{Mode, Rgb, Theme, Tokens};
use lexidrift_i18n::{Text, Translator, id};
use std::collections::BTreeMap;
use std::fmt::Write;

const STYLE: &str = include_str!("style.css");
/// How many of the most common mistakes a chart shows.
const SHOWN: usize = 7;

/// What every part of the page needs.
#[derive(Clone, Copy)]
struct Paper {
    words: Translator,
    tokens: Tokens,
}

impl Paper {
    fn text(self, text: Text) -> String {
        safe(self.words.text(text))
    }

    fn heading(self, text: Text) -> String {
        format!("<h2>{}</h2>", self.text(text))
    }
}

/// One round in full.
pub fn round(app: &App, screen: &ReportScreen) -> String {
    let paper = paper(app);
    let words = paper.words;
    let (round, kind) = (&screen.round, kind_name(app, &screen.round.kind));
    let mut body = title(paper, id::REPORT_TITLE, &[date(round.id.0), safe(&kind)]);

    let cards = gauges(words, round).map(|g| gauge(paper, &g)).concat();
    let _ = write!(body, "<div class=gauges>{cards}</div>");
    body += &line(&words.fill(id::RESULTS_COMPARED, &[("kind", &kind)]));
    if let Some(rate) = correct_keys_per_second(screen.lines.iter().map(|d| &d.analysis)) {
        body += &line(&words.fill(id::COMMON_CORRECT_KEYS, &[("rate", &words.number(rate, 1))]));
    }

    let mut rounds = app.round_scores();
    rounds.truncate(rounds.iter().position(|r| r.id == round.id).map_or(0, |i| i + 1));
    let same: Vec<_> = rounds.iter().filter(|r| r.kind == round.kind).collect();
    let charts = over_time(paper, &same);
    if !charts.is_empty() {
        body += &paper.heading(id::PRINT_OVER_TIME);
        body += &line(paper.words.text(id::PRINT_OVER_TIME_ABOUT));
        body += &charts;
    }

    body += &paper.heading(id::REPORT_MISTAKES);
    body += &mistakes(paper, &screen.lines);
    if let Some(layout) = layout(app, &round.kind.layout) {
        body += &charts::keyboard(paper.tokens, &screen.map, layout, 1);
        body += &line(words.text(id::REPORT_KEYS));
    }
    body += &appendix::view(app, paper, &[&round.kind.layout]);
    page(paper, &body)
}

/// All rounds: one part for each keyboard, then the list.
pub fn all(app: &App) -> String {
    let paper = paper(app);
    let rounds = app.round_scores();
    let count = paper.words.fill(id::PRINT_ROUNDS, &[("rounds", &rounds.len())]);
    let now = crate::app::now_ms();
    let made = paper.words.fill(id::PRINT_MADE, &[("when", &when(now))]);
    let made = safe(&made).replace(&when(now), &date(now));
    let mut body = title(paper, id::REPORT_ALL, &[safe(&count), made]);
    let used: Vec<&Layout> =
        app.layouts.iter().filter(|l| rounds.iter().any(|r| r.kind.layout == l.id)).collect();
    for layout in &used {
        body += &one_keyboard(app, paper, layout, &rounds);
    }
    body += &paper.heading(id::PRINT_ALL_ROUNDS);
    body += &table(app, paper, &rounds);
    let used: Vec<&str> = used.iter().map(|l| l.id.as_str()).collect();
    body += &appendix::view(app, paper, &used);
    page(paper, &body)
}

fn one_keyboard(app: &App, paper: Paper, layout: &Layout, rounds: &[RoundScore]) -> String {
    let words = paper.words;
    let entries: Vec<_> = app.done.iter().filter(|d| d.trial.layout == layout.id).map(Done::entry).collect();
    let map = build(&entries, layout);
    let mut part = format!("<h2>{}</h2>", safe(&layout.name));
    part += &line(&words.fill(id::MAP_COUNTS, &[("lines", &map.lines), ("sessions", &map.sessions.len())]));
    if let Some(accuracy) = map.accuracy {
        part += &line(&accuracy_line(words, id::MAP_RIGHT, &accuracy, 1));
    }
    if let Some(gaps) = map.interval_ms {
        part += &line(&gaps_line(words, &gaps));
    }
    part += &charts::keyboard(paper.tokens, &map, layout, TRIES_FOR_COLOUR);
    part += &line(words.text(id::MAP_LEGEND));
    part += &common_mistakes(paper, &map);

    let mut kinds: BTreeMap<&Kind, Vec<&RoundScore>> = BTreeMap::new();
    for round in rounds.iter().filter(|r| r.kind.layout == layout.id) {
        kinds.entry(&round.kind).or_default().push(round);
    }
    let charts: Vec<_> = kinds
        .into_iter()
        .map(|(kind, rounds)| (kind, over_time(paper, &rounds)))
        .filter(|(_, charts)| !charts.is_empty())
        .collect();
    if !charts.is_empty() {
        let _ = write!(part, "<h3>{}</h3>", paper.text(id::PRINT_OVER_TIME));
        part += &line(words.text(id::PRINT_OVER_TIME_ABOUT));
        for (kind, charts) in charts {
            let _ = write!(
                part,
                "<section class=kind><h4>{}</h4>{charts}</section>",
                safe(&kind_name(app, kind))
            );
        }
    }
    part
}

/// The words and letters that go wrong most, as bars. Once is not common yet.
fn common_mistakes(paper: Paper, map: &MistakeMap) -> String {
    let words = paper.words;
    let quoted = |word: &str| format!("\"{word}\"");
    let times =
        |count: usize, tries: usize| words.fill(id::PRINT_COUNT, &[("count", &count), ("tries", &tries)]);
    let mistyped = map.words.iter().filter(|w| w.count > 1).take(SHOWN).map(|w| Bar {
        name: words.fill(id::PATTERN_TYPED, &[("typed", &quoted(&w.typed)), ("expected", &quoted(&w.word))]),
        count: w.count,
        note: times(w.count, w.tries),
    });
    let letters = map.patterns.iter().filter(|p| p.count > 1).take(SHOWN).map(|p| Bar {
        name: words.pattern(p),
        count: p.count,
        note: times(p.count, p.tries),
    });
    let parts = [(id::MAP_WORDS, mistyped.collect::<Vec<_>>()), (id::MAP_LETTERS, letters.collect())];
    let parts = parts.into_iter().filter(|(_, bars)| !bars.is_empty());
    let parts = parts.map(|(name, bars)| {
        format!("<section><h3>{}</h3>{}</section>", paper.text(name), charts::bars(&bars))
    });
    let mistakes: String = parts.collect();
    if mistakes.is_empty() {
        return mistakes;
    }
    format!("<h3>{}</h3><div class=two>{mistakes}</div>", paper.text(id::PRINT_COMMON))
}

/// Right first time and speed of these rounds, which are all of one kind. Empty when there is nothing to compare.
fn over_time(paper: Paper, rounds: &[&RoundScore]) -> String {
    let words = paper.words;
    let rounds: Vec<_> = rounds.iter().filter(|r| r.places.right != Place::TooShort).collect();
    if rounds.len() < 2 {
        return String::new();
    }
    let day = |r: &RoundScore| when(r.id.0).chars().take(10).collect::<String>();
    let days = (day(rounds[0]), day(rounds[rounds.len() - 1]));
    let dot = |value: f64, place| Dot { value: value.round(), best: place == Place::NewBest };
    let right: Vec<_> = rounds.iter().map(|r| dot(r.score.right, r.places.right)).collect();
    let speed: Vec<_> = rounds.iter().filter_map(|r| Some(dot(r.score.speed?, r.places.speed))).collect();
    let chart = |name, dots: &[Dot], most, number: &dyn Fn(f64) -> String| {
        let chart = charts::over_time(paper.tokens, dots, most, &days, number);
        format!("<figure><figcaption>{}</figcaption>{chart}</figure>", paper.text(name))
    };
    format!(
        "<div class=two>{}{}</div>",
        chart(id::RESULTS_GAUGE_RIGHT, &right, Some(100.0), &|n| words.percent(n)),
        chart(id::RESULTS_GAUGE_SPEED, &speed, None, &|n| words.number(n, 0)),
    )
}

fn gauge(paper: Paper, gauge: &Gauge) -> String {
    let star = if gauge.star { charts::star(paper.tokens) } else { String::new() };
    let note = safe(gauge.note.as_deref().unwrap_or_default());
    format!(
        "<div class=card>{}<strong>{}</strong><p class=note>{star} {note}</p></div>",
        charts::gauge(paper.tokens, gauge.full, &gauge.value),
        safe(gauge.name),
    )
}

fn mistakes(paper: Paper, lines: &[Done]) -> String {
    let words = paper.words;
    let list = lines.iter().flat_map(|d| &d.analysis.mistakes).map(|m| {
        let what = words.mistake(m);
        if m.corrected {
            let what = words.fill(id::RESULTS_FIXED_IT, &[("mistake", &what)]);
            format!("<li class=good>{}</li>", safe(&what))
        } else {
            format!("<li class=bad>{}</li>", safe(&what))
        }
    });
    let list: String = list.collect();
    if list.is_empty() { line(words.text(id::RESULTS_NO_MISTAKES)) } else { format!("<ul>{list}</ul>") }
}

/// Newest first, as on the screen.
fn table(app: &App, paper: Paper, rounds: &[RoundScore]) -> String {
    let words = paper.words;
    let names = [id::PRINT_WHEN, id::PRINT_WHAT, id::RESULTS_GAUGE_RIGHT, id::RESULTS_GAUGE_SPEED];
    let names: String = names.map(|n| format!("<th>{}</th>", paper.text(n))).concat();
    let star = |place| if place == Place::NewBest { charts::star(paper.tokens) } else { String::new() };
    let rows: String = rounds
        .iter()
        .rev()
        .map(|r| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{} {}</td><td>{} {}</td></tr>",
                date(r.id.0),
                safe(&kind_name(app, &r.kind)),
                words.percent(r.score.right),
                star(r.places.right),
                r.score.speed.map(|s| words.number(s, 0)).unwrap_or_default(),
                star(r.places.speed),
            )
        })
        .collect();
    let legend = format!(
        "<p class=\"note legend\">{} {}</p>",
        charts::star(paper.tokens),
        paper.text(id::REPORT_STAR)
    );
    format!("{legend}<table><thead><tr>{names}</tr></thead><tbody>{rows}</tbody></table>")
}

/// Paper is light, whatever the screen is. The person's own colour stays.
fn paper(app: &App) -> Paper {
    let theme = Theme { mode: Mode::Light, accent: app.settings.accent };
    Paper { words: app.words(), tokens: theme.tokens() }
}

fn layout<'a>(app: &'a App, id: &str) -> Option<&'a Layout> {
    app.layouts.iter().find(|l| l.id == id)
}

fn title(paper: Paper, title: Text, about: &[String]) -> String {
    let about: String = about.iter().map(|a| format!("<p>{a}</p>")).collect();
    let logo = base64(crate::LOGO);
    format!(
        "<header><img src=\"data:image/png;base64,{logo}\" alt=\"\"><div><h1>LexiDrift: {}</h1>{about}</div></header>",
        paper.text(title)
    )
}

fn page(paper: Paper, body: &str) -> String {
    let t = paper.tokens;
    let colours: String = [
        ("card", t.button),
        ("line", t.border),
        ("ink", t.text),
        ("accent", t.accent),
        ("good", t.good),
        ("bad", t.bad),
    ]
    .map(|(name, colour)| format!("--{name}:{};", css(colour)))
    .concat();
    let direction = if paper.words.rtl() { "rtl" } else { "ltr" };
    format!(
        "<!doctype html><html lang=\"{}\" dir={direction}><meta charset=utf-8>\
         <meta http-equiv=Content-Security-Policy content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data:\">\
         <title>LexiDrift: {}</title><style>:root{{{colours}}}{STYLE}</style><body>{body}</body></html>",
        paper.words.code(),
        paper.text(id::REPORT_TITLE),
    )
}

/// Date and time keep their order, also between Arabic words.
fn date(ms: u64) -> String {
    format!("<bdi dir=ltr>{}</bdi>", safe(&when(ms)))
}

fn line(text: &str) -> String {
    format!("<p>{}</p>", safe(text))
}

/// Typed text can hold anything, also what looks like a part of the page.
fn safe(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn css(colour: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", colour.0, colour.1, colour.2)
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let bits = (0..3).fold(0, |bits, i| bits << 8 | usize::from(part.get(i).copied().unwrap_or(0)));
        for i in 0..4 {
            let letter = LETTERS[bits >> (18 - 6 * i) & 63];
            text.push(if i <= part.len() { char::from(letter) } else { '=' });
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_text_cannot_become_a_part_of_the_page() {
        assert_eq!(safe("<b> & \"x\""), "&lt;b&gt; &amp; &quot;x&quot;");
    }

    #[test]
    fn base64_is_written_as_the_standard_says() {
        let pairs = [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg==")];
        for (bytes, text) in pairs {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
    }
}
