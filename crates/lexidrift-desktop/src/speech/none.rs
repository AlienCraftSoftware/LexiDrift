//! For systems the `tts` library does not know, such as FreeBSD: lines are shown, never spoken.

use super::{Command, Log};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

/// Never made.
pub enum Sound {}

pub fn run(_: &Receiver<Command>, ready: &Sender<Result<Vec<String>, String>>, _: &Arc<Mutex<Log>>) {
    let _ = ready.send(Err("no voice in this version".to_owned()));
}
