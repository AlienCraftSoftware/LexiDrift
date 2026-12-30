//! The last pages: how the numbers came about, the research, the tests, and what nobody knows yet.

use super::{Paper, layout, line, safe};
use crate::app::App;
use lexidrift_core::score::ENOUGH_LINES;
use lexidrift_i18n::{Text, id};
use std::fmt::{Display, Write};

/// The test on made-up typing. Its home is `docs/science/README.md`.
const MADE_UP_TEST: [(&str, &dyn Display); 5] =
    [("fixed", &53), ("mistakes", &156), ("wrong", &2), ("spoiled", &0), ("right", &1302)];

/// The papers named in the texts, with their numbers in `docs/science/references/README.md`.
const PAPERS: [(&str, &str, &str); 5] = [
    ("[1]", "Abecassis, Magen, Weintraub (2025). Reading and Writing.", "10.1007/s11145-025-10697-x"),
    ("[2]", "Damerau (1964). Communications of the ACM.", "10.1145/363958.363994"),
    ("[3]", "Dhakal, Feit, Kristensson, Oulasvirta (2018). CHI.", "10.1145/3173574.3174220"),
    ("[13]", "Rello, Ballesteros, Bigham (2015). ASSETS.", "10.1145/2700648.2809850"),
    ("", "Wilson (1927). Journal of the American Statistical Association.", "10.1080/01621459.1927.10502953"),
];

pub fn view(app: &App, paper: Paper, keyboards: &[&str]) -> String {
    let words = paper.words;
    let mut part = format!("<div class=appendix><h2>{}</h2>", paper.text(id::PRINT_APPENDIX));
    let heading = |text: Text| format!("<h3>{}</h3>", paper.text(text));
    let lines = |texts: &[Text]| texts.iter().map(|t| line(words.text(*t))).collect::<String>();

    part += &heading(id::PRINT_COLLECTED);
    part += &lines(&[id::PRINT_COLLECTED_KEYS, id::PRINT_COLLECTED_RIGHT, id::PRINT_COLLECTED_SPEED]);
    part += &line(&words.fill(id::PRINT_COLLECTED_COMPARE, &[("lines", &ENOUGH_LINES)]));
    part += &lines(&[id::PRINT_COLLECTED_HABIT]);

    part += &heading(id::PRINT_SCIENCE);
    part += &lines(&[
        id::PRINT_SCIENCE_FIELDS,
        id::PRINT_SCIENCE_KINDS,
        id::PRINT_SCIENCE_TASK,
        id::PRINT_SCIENCE_PEOPLE,
        id::PRINT_SCIENCE_WORDS,
    ]);

    part += &heading(id::PRINT_TESTED);
    part += &line(&words.fill(id::PRINT_TESTED_MADE_UP, &MADE_UP_TEST));
    part += &lines(&[id::PRINT_TESTED_YOURS]);
    let used = app.keyboards.iter().filter(|k| keyboards.contains(&k.layout.as_str()));
    for (keyboard, test) in used.filter_map(|k| Some((k, k.test?))) {
        let name = layout(app, &keyboard.layout).map_or("", |l| l.name.as_str());
        let result = words.fill(id::FIXES_TEST, &[("fixed", &test.fixed), ("mistakes", &test.mistakes)]);
        let spoiled = words.fill(id::FIXES_SPOILED, &[("count", &(test.spoiled + test.fixed_wrongly))]);
        let _ = write!(
            part,
            "<p class=card><strong>{}</strong><br>{}<br>{}</p>",
            safe(name),
            safe(&result),
            safe(&spoiled)
        );
    }

    part += &heading(id::PRINT_UNKNOWN);
    part += &lines(&[
        id::PRINT_UNKNOWN_HELP,
        id::PRINT_UNKNOWN_LIMITS,
        id::PRINT_UNKNOWN_PAPERS,
        id::MAP_NOT_MEDICAL,
    ]);

    let _ = write!(part, "<section class=papers>{}", heading(id::PRINT_PAPERS));
    for (number, paper, doi) in PAPERS {
        let name = format!("{number} {paper}");
        let name = name.trim_start();
        let _ = write!(
            part,
            "<p class=note dir=ltr>{name} <a href=\"https://doi.org/{doi}\">doi.org/{doi}</a></p>"
        );
    }
    part + "</section></div>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_facts_are_those_of_the_science_pages() {
        let science = include_str!("../../../../docs/science/README.md").replace(['\r', '\n'], " ");
        let science = science.split_whitespace().collect::<Vec<_>>().join(" ");
        let [fixed, mistakes, wrong, _, right] = MADE_UP_TEST.map(|(_, n)| n.to_string());
        let test = format!(
            "fixed {fixed} of {mistakes} mistyped words, changed {wrong} into another wrong word, and spoiled none of \
             {right} right words"
        );
        assert!(science.contains(&test), "{test}");

        let papers = include_str!("../../../../docs/science/references/README.md");
        let method = include_str!("../../../../docs/science/method.md");
        for (number, paper, doi) in PAPERS {
            let author = paper.split([' ', ',']).next().unwrap();
            let entry = if number.is_empty() {
                method
            } else {
                papers.split("\n**").find(|e| e.starts_with(number)).unwrap()
            };
            assert!(entry.contains(doi) && entry.contains(author), "{number} {paper}");
        }
    }
}
