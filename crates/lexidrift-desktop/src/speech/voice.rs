//! The voices of the computer, through the `tts` library.

use super::{Command, Log};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use tts::Tts;
pub use tts::UtteranceId as Sound;

pub fn run(inbox: &Receiver<Command>, ready: &Sender<Result<Vec<String>, String>>, log: &Arc<Mutex<Log>>) {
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
