//! Puts the product texts from `i18n/*.tsv` at the top of `README.md` and into one short page for each
//! other language: `cargo run -p lexidrift-readme`

use lexidrift_i18n::{Translator, id};
use std::path::{Path, PathBuf};
use std::{fs, io};

const START: &str = "<!-- Made from i18n by tools/readme. Do not edit here. -->\n";
const END: &str = "<!-- The end of the part made by tools/readme. -->\n";

struct Page {
    path: PathBuf,
    text: String,
}

fn main() -> io::Result<()> {
    for page in pages()? {
        fs::create_dir_all(page.path.parent().expect("pages are in a folder"))?;
        fs::write(page.path, page.text)?;
    }
    Ok(())
}

fn pages() -> io::Result<Vec<Page>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let main = root.join("README.md");
    let guide = fs::read_to_string(&main)?.replace("\r\n", "\n");
    let guide = guide.split_once(END).map_or(guide.as_str(), |(_, rest)| rest);
    Ok(Translator::for_documents()
        .map(|t| {
            if t.code() == "en" {
                return Page {
                    path: main.clone(),
                    text: format!("{START}{}{END}{guide}", top(t, "docs/", "")),
                };
            }
            let link = format!(
                "\n<p align=\"center\"><a href=\"../../README.md\">{}</a></p>\n",
                t.text(id::README_FULL_GUIDE)
            );
            let (open, close) = if t.rtl() { ("<div dir=\"rtl\">\n\n", "\n</div>\n") } else { ("", "") };
            let text = format!("{START}{open}{}{link}{close}", top(t, "../", "../../"));
            Page { path: root.join("docs/readme").join(file_name(t)), text }
        })
        .collect())
}

fn file_name(t: Translator) -> String {
    format!("README.{}.md", t.code())
}

/// The languages, the banner that suits the reader's light or dark mode, and the product texts. `docs` and `root` lead there from the page.
fn top(t: Translator, docs: &str, root: &str) -> String {
    let languages: Vec<String> = Translator::for_documents()
        .map(|other| match other.code() {
            code if code == t.code() => format!("<b>{}</b>", other.name()),
            "en" => format!("<a href=\"{root}README.md\">{}</a>", other.name()),
            _ => format!("<a href=\"{docs}readme/{}\">{}</a>", file_name(other), other.name()),
        })
        .collect();
    format!(
        "<p align=\"center\">\n  {}\n</p>\n\n\
         <p align=\"center\">\n  <picture>\n    \
         <source media=\"(prefers-color-scheme: dark)\" srcset=\"{docs}brand/banner/dark.jpeg\">\n    \
         <img src=\"{docs}brand/banner/light.jpeg\" width=\"800\" alt=\"{}\">\n  \
         </picture>\n</p>\n\n\
         <h1 align=\"center\">LexiDrift</h1>\n\n\
         <p align=\"center\"><b>{}</b></p>\n\n{}\n\n{}\n",
        languages.join(" ·\n  "),
        t.text(id::PRODUCT_SHORT_DESCRIPTION),
        t.text(id::PRODUCT_TAGLINE),
        t.text(id::PRODUCT_DESCRIPTION),
        t.text(id::PRODUCT_STATUS),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_pages_match_the_catalogs() {
        for page in super::pages().unwrap() {
            let saved = std::fs::read_to_string(&page.path).unwrap_or_default().replace("\r\n", "\n");
            assert!(saved == page.text, "{}: run cargo run -p lexidrift-readme", page.path.display());
        }
    }
}
