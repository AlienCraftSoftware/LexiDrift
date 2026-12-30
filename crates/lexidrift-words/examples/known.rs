//! Reads words, one on each line, and prints those that this computer's word list knows. `ML/lexidrift_ml/fair.py` asks it.

use std::io::stdin;
use std::path::Path;

fn main() {
    let lang = std::env::args().nth(1).unwrap_or("en".into());
    let list = lexidrift_words::open(&lang, Path::new(""))
        .expect("this computer has no word list for that language");
    for word in stdin().lines().map_while(Result::ok).filter(|word| list.knows(word)) {
        println!("{word}");
    }
}
