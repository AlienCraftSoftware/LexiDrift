//! A made-up person who types with habits we choose, to check that the map finds them.

use lexidrift_core::layout::Layout;
use lexidrift_core::plan::built_in_lines;
use lexidrift_core::record::{Cue, Source, SpeechMark, Trial};
use lexidrift_core::rng::Rng;
use lexidrift_core::trial::{ActiveTrial, KeyInput};

pub struct Habits {
    /// How often any letter becomes a random other letter.
    pub noise: f64,
    /// `the` typed as `teh`, this often.
    pub teh: f64,
    /// b typed as d, only when listening.
    pub b_as_d_when_hearing: f64,
    /// The last letter of a word left out.
    pub drops_last: f64,
}

impl Habits {
    pub fn example() -> Self {
        Self { noise: 0.02, teh: 0.6, b_as_d_when_hearing: 0.6, drops_last: 0.0 }
    }
}

pub fn session(layout: &Layout, habits: &Habits, rounds: u32, seed: u64) -> Vec<Trial> {
    let mut rng = Rng::new(seed);
    let letters = layout.letters();
    let mut trials = Vec::new();
    for round in 0..rounds {
        let source = [Source::Paragraph, Source::Words, Source::Letters][round as usize % 3];
        let cue = [Cue::See, Cue::Hear, Cue::Both][(round / 3) as usize % 3];
        let lines = built_in_lines(source, cue, layout, &mut rng).unwrap();
        for (i, line) in lines.iter().enumerate() {
            let mut typing: Vec<char> = Vec::new();
            for word in line.target.split(' ') {
                if !typing.is_empty() {
                    typing.push(' ');
                }
                if word == "the" && rng.chance(habits.teh) {
                    typing.extend("teh".chars());
                    continue;
                }
                let length = word.chars().count();
                let kept = if length > 2 && rng.chance(habits.drops_last) { length - 1 } else { length };
                for c in word.chars().take(kept) {
                    typing.push(if c == 'b' && cue == Cue::Hear && rng.chance(habits.b_as_d_when_hearing) {
                        'd'
                    } else if c.is_alphabetic() && rng.chance(habits.noise) {
                        *rng.pick(&letters)
                    } else {
                        c
                    });
                }
            }
            let mut trial = ActiveTrial::new(line, layout, source, cue, round, i as u32, 0);
            let mut t = 600_000;
            for c in typing {
                // q is this person's slow letter.
                t += if c == 'q' { 400_000 } else { *rng.pick(&[130_000, 150_000, 180_000]) };
                let (code, shift) = layout.key_for(c).expect("a character with a key");
                for (t, down) in [(t, true), (t + 70_000, false)] {
                    let key = KeyInput { t, code, down, shift, caps: false, repeat: false, touch: None };
                    trial.key(layout, &key);
                }
            }
            trials.extend(trial.finish(t, vec![SpeechMark { t: 100_000, started: true }]));
        }
    }
    trials
}
