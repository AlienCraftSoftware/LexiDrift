//! Prints a session typed by a made-up person with known habits, to try the map without real data:
//! `cargo run -p lexidrift-core --example simulate -- en 90 1 > session.jsonl`

use lexidrift_core::layout::Layout;
use lexidrift_core::record::{Input, SCHEMA, SessionHeader};

#[path = "../tests/typist/mod.rs"]
mod typist;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [lang, rounds, seed] = args.as_slice() else { panic!("usage: simulate <lang> <rounds> <seed>") };
    let layout = Layout::built_in().into_iter().find(|l| l.lang == *lang).expect("a built-in language");
    let seed: u64 = seed.parse().expect("a number");
    let started_ms = 1_767_000_000_000 + seed * 86_400_000;
    let header =
        SessionHeader { schema: SCHEMA, started_ms, app: "SIMULATED".into(), input: Input::Keyboard };
    println!("{}", serde_json::to_string(&header).unwrap());
    let rounds = rounds.parse().expect("a number");
    for trial in typist::session(&layout, &typist::Habits::example(), rounds, seed) {
        println!("{}", serde_json::to_string(&trial).unwrap());
    }
}
