//! One line being typed: applies key events to the text and builds the [`Trial`] to save.

use crate::layout::Layout;
use crate::plan::Line;
use crate::record::{Cue, KeyEvent, Source, SpeechMark, Trial};

/// A key event from an interface, already timed in microseconds since the line appeared.
#[derive(Debug, Clone)]
pub struct KeyInput<'a> {
    pub t: u64,
    pub code: &'a str,
    pub down: bool,
    pub shift: bool,
    pub caps: bool,
    pub repeat: bool,
    pub touch: Option<[f32; 2]>,
}

pub struct ActiveTrial {
    trial: Trial,
}

impl ActiveTrial {
    pub fn new(
        line: &Line,
        layout: &Layout,
        source: Source,
        cue: Cue,
        round: u32,
        index: u32,
        now_ms: u64,
    ) -> Self {
        Self {
            trial: Trial {
                round,
                line: index,
                layout: layout.id.clone(),
                source,
                cue,
                target: line.target.clone(),
                typed: String::new(),
                shown_ms: now_ms,
                duration_us: 0,
                replays: 0,
                speech: Vec::new(),
                keys: Vec::new(),
            },
        }
    }

    pub fn typed(&self) -> &str {
        &self.trial.typed
    }

    pub fn key(&mut self, layout: &Layout, key: &KeyInput) {
        let text = (key.down && key.code != "Backspace")
            .then(|| layout.output(key.code, key.shift, key.caps))
            .flatten()
            .map(str::to_owned);
        if key.down {
            apply(&mut self.trial.typed, key.code, text.as_deref());
        }
        self.trial.keys.push(KeyEvent {
            t: key.t,
            code: key.code.to_owned(),
            down: key.down,
            text,
            repeat: key.repeat,
            touch: key.touch,
        });
    }

    pub fn replayed(&mut self) {
        self.trial.replays += 1;
    }

    /// Finishes the line. `None` if nothing was typed: a skipped line says nothing about typing.
    pub fn finish(mut self, duration_us: u64, speech: Vec<SpeechMark>) -> Option<Trial> {
        self.trial.duration_us = duration_us;
        self.trial.speech = speech;
        (!self.trial.typed.trim().is_empty()).then_some(self.trial)
    }
}

/// The effect of one key press on the text. Also used to replay saved events.
pub(crate) fn apply(typed: &mut String, code: &str, text: Option<&str>) {
    if code == "Backspace" {
        typed.pop();
    } else if let Some(text) = text {
        typed.push_str(text);
    }
}
