//! Speaks with the voices installed in Windows, on its own thread so typing never waits for it.

use lexidrift_core::record::SpeechMark;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tts::{Tts, UtteranceId};

enum Command {
    Speak { text: String, lang: String, speed: f32, line: Line },
    Stop,
}

/// Which line a sound belongs to, and when that line appeared.
#[derive(Clone, Copy)]
struct Line {
    id: u64,
    shown: Instant,
}

#[derive(Default)]
struct Log {
    line: u64,
    marks: Vec<SpeechMark>,
    playing: Option<(UtteranceId, Line)>,
    error: Option<String>,
}

impl Log {
    fn mark(&mut self, line: Line, started: bool) {
        // A late sound from an earlier line must not be saved with this one.
        if line.id == self.line {
            let t = line.shown.elapsed().as_micros() as u64;
            self.marks.push(SpeechMark { t, started });
        }
    }
}

pub struct Speech {
    commands: Sender<Command>,
    log: Arc<Mutex<Log>>,
    /// Languages with a voice, or why there is no speech at all.
    pub languages: Result<Vec<String>, String>,
    line: Line,
}

impl Speech {
    pub fn start() -> Self {
        let (commands, inbox) = channel();
        let (ready, languages) = channel();
        let log = Arc::new(Mutex::new(Log::default()));
        let shared = log.clone();
        std::thread::spawn(move || run(&inbox, &ready, &shared));
        let languages = languages.recv().unwrap_or_else(|_| Err("the voice stopped working".to_owned()));
        Self { commands, log, languages, line: Line { id: 0, shown: Instant::now() } }
    }

    pub fn can_speak(&self, lang: &str) -> bool {
        self.languages.as_ref().is_ok_and(|all| all.iter().any(|l| l == lang))
    }

    /// Call when a line appears. Sounds are timed from here.
    pub fn begin_line(&mut self, shown: Instant) {
        self.stop();
        self.line = Line { id: self.line.id + 1, shown };
        let mut log = self.log.lock().unwrap();
        log.line = self.line.id;
        log.marks.clear();
    }

    pub fn speak(&self, text: &str, lang: &str, speed: f32) {
        let command = Command::Speak { text: text.to_owned(), lang: lang.to_owned(), speed, line: self.line };
        if self.commands.send(command).is_err() {
            self.log.lock().unwrap().error = Some("the voice stopped working".to_owned());
        }
    }

    pub fn stop(&self) {
        // If the thread is gone there is nothing left to stop.
        let _ = self.commands.send(Command::Stop);
    }

    pub fn take_marks(&self) -> Vec<SpeechMark> {
        std::mem::take(&mut self.log.lock().unwrap().marks)
    }

    pub fn take_error(&self) -> Option<String> {
        self.log.lock().unwrap().error.take()
    }
}

fn run(inbox: &Receiver<Command>, ready: &Sender<Result<Vec<String>, String>>, log: &Arc<Mutex<Log>>) {
    let (mut tts, voices) = match open(log) {
        Ok(opened) => opened,
        Err(e) => {
            let _ = ready.send(Err(e.to_string()));
            return;
        }
    };
    let languages = voices.iter().map(|v| v.language().primary_language().to_owned()).collect();
    let _ = ready.send(Ok(languages));

    while let Ok(command) = inbox.recv() {
        let result = match command {
            Command::Stop => tts.stop().map(|_| ()),
            Command::Speak { text, lang, speed, line } => (|| {
                tts.stop()?;
                if let Some(voice) = voices.iter().find(|v| v.language().primary_language() == lang) {
                    tts.set_voice(voice)?;
                }
                tts.set_rate(speed)?;
                let id = tts.speak(text, true)?;
                let mut log = log.lock().unwrap();
                log.playing = id.map(|id| (id, line));
                log.mark(line, true);
                Ok(())
            })(),
        };
        if let Err(e) = result {
            log.lock().unwrap().error = Some(e.to_string());
        }
    }
}

fn open(log: &Arc<Mutex<Log>>) -> Result<(Tts, Vec<tts::Voice>), tts::Error> {
    let tts = Tts::default()?;
    let voices = tts.voices()?;
    let log = log.clone();
    tts.on_utterance_end(Some(Box::new(move |ended| {
        let mut log = log.lock().unwrap();
        if let Some((id, line)) = log.playing
            && id == ended
        {
            log.playing = None;
            log.mark(line, false);
        }
    })))?;
    Ok((tts, voices))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Plays sound, so it only runs when asked: `cargo test -p lexidrift-desktop -- --ignored`.
    #[test]
    #[ignore = "plays sound and needs English and Arabic Windows voices"]
    fn speaks_english_and_arabic_and_reports_both_ends() {
        let mut speech = Speech::start();
        for (lang, text) in [("en", "hello"), ("ar", "سلام")] {
            assert!(speech.can_speak(lang), "{:?}", speech.languages);
            speech.begin_line(Instant::now());
            speech.speak(text, lang, 1.0);
            std::thread::sleep(Duration::from_secs(4));
            let marks = speech.take_marks();
            assert_eq!(speech.take_error(), None);
            assert_eq!(marks.iter().map(|m| m.started).collect::<Vec<_>>(), [true, false], "{lang}");
            assert!(marks[1].t > marks[0].t + 200_000);
        }
    }
}
