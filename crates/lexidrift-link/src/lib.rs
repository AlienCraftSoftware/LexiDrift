//! How the keyboard, which runs inside every program, asks the one LexiDrift app about a word: over a named
//! pipe that other computers cannot reach. Nothing is written down on the way.
//!
//! The keyboard may never make anyone wait. When the app is closed, busy or too slow, there is no answer.
#![cfg(windows)]

use lexidrift_core::live::{Answer, Question};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_IO_PENDING, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, GENERIC_READ, GENERIC_WRITE,
    HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_FLAGS_AND_ATTRIBUTES,
    FILE_SHARE_NONE, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile, SECURITY_IDENTIFICATION,
    SECURITY_SQOS_PRESENT, WriteFile,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeServerProcessId, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::{Error, HSTRING, Result};

/// Longer than any question or answer. One that does not fit is let go.
const MOST_BYTES: usize = 4096;
/// How long the app waits for a keyboard that has started asking.
const PATIENCE: Duration = Duration::from_millis(200);

/// Each data folder has its own, so a second app with other data does not answer for the first.
fn name(folder: &Path) -> HSTRING {
    let bytes = folder.to_string_lossy().to_lowercase().replace('/', "\\");
    // FNV-1a: the same in every program.
    let hash = bytes
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, b| (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    HSTRING::from(format!(r"\\.\pipe\LexiDrift-{hash:016x}"))
}

struct Owned(HANDLE);

// SAFETY: a handle is only a number, and Windows lets any thread use it.
unsafe impl Send for Owned {}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: nobody else closes it.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// One end of the pipe. Every step has a time limit.
struct End {
    pipe: Owned,
    event: Owned,
}

impl End {
    fn new(pipe: HANDLE) -> Result<Self> {
        let pipe = Owned(pipe);
        // SAFETY: a new event without a name.
        let event = Owned(unsafe { CreateEventW(None, true, false, None) }?);
        Ok(Self { pipe, event })
    }

    /// Starts a step and waits until it is done or the time is up. Gives the number of bytes.
    fn step(
        &self,
        wait: Option<Duration>,
        start: impl FnOnce(*mut OVERLAPPED) -> Result<()>,
    ) -> Result<usize> {
        let mut state = OVERLAPPED { hEvent: self.event.0, ..OVERLAPPED::default() };
        let mut bytes = 0;
        match start(&raw mut state) {
            Err(e) if e.code() == ERROR_PIPE_CONNECTED.to_hresult() => return Ok(0),
            Err(e) if e.code() != ERROR_IO_PENDING.to_hresult() => return Err(e),
            _ => {}
        }
        let wait = wait.map_or(INFINITE, |wait| wait.as_millis() as u32);
        // SAFETY: `state` and the caller's buffer live until Windows is done with them, because the last call
        // waits for that, also after stopping the step.
        unsafe {
            if WaitForSingleObject(self.event.0, wait) != WAIT_OBJECT_0 {
                let _ = CancelIoEx(self.pipe.0, Some(&raw const state));
            }
            GetOverlappedResult(self.pipe.0, &raw const state, &raw mut bytes, true)?;
        }
        Ok(bytes as usize)
    }

    /// Sends one line.
    fn send(&self, line: &str, wait: Duration) -> Result<()> {
        let bytes = [line.as_bytes(), b"\n"].concat();
        // SAFETY: see `step`.
        let sent =
            self.step(Some(wait), |s| unsafe { WriteFile(self.pipe.0, Some(&bytes), None, Some(s)) })?;
        if sent == bytes.len() { Ok(()) } else { Err(Error::empty()) }
    }

    /// Reads one line.
    fn receive(&self, wait: Duration) -> Result<String> {
        let (until, mut line) = (Instant::now() + wait, Vec::new());
        while line.last() != Some(&b'\n') {
            let mut buffer = [0; MOST_BYTES];
            let left = Some(until.saturating_duration_since(Instant::now()));
            // SAFETY: see `step`.
            let got =
                self.step(left, |s| unsafe { ReadFile(self.pipe.0, Some(&mut buffer), None, Some(s)) })?;
            line.extend_from_slice(&buffer[..got]);
            if got == 0 || line.len() > MOST_BYTES {
                return Err(Error::empty());
            }
        }
        line.pop();
        String::from_utf8(line).map_err(|_| Error::empty())
    }
}

/// Asks the app. `None` when it has nothing better, and an error when it does not answer in time.
pub fn ask(folder: &Path, question: &Question, wait: Duration) -> Result<Option<Answer>> {
    let until = Instant::now() + wait;
    let left = || until.saturating_duration_since(Instant::now());
    let name = name(folder);
    let flags = FILE_FLAGS_AND_ATTRIBUTES(
        FILE_FLAG_OVERLAPPED.0 | SECURITY_SQOS_PRESENT.0 | SECURITY_IDENTIFICATION.0,
    );
    let pipe = loop {
        // SAFETY: the name outlives the call. The app may learn who asks, but not act as them.
        let opened = unsafe {
            let access = GENERIC_READ.0 | GENERIC_WRITE.0;
            CreateFileW(&name, access, FILE_SHARE_NONE, None, OPEN_EXISTING, flags, None)
        };
        match opened {
            Ok(pipe) => break pipe,
            // It is just answering another program.
            Err(e) if e.code() == ERROR_PIPE_BUSY.to_hresult() && !left().is_zero() => {
                std::thread::sleep(Duration::from_millis(1));
            }
            Err(e) => return Err(e),
        }
    };
    let end = End::new(pipe)?;
    if !is_ours(&end.pipe) {
        return Err(Error::empty());
    }
    let nonsense = |_| Error::empty();
    end.send(&serde_json::to_string(question).map_err(nonsense)?, left())?;
    serde_json::from_str(&end.receive(left())?).map_err(nonsense)
}

/// Somebody else signed in to this computer could have taken the name first. They may not hear a word.
fn is_ours(pipe: &Owned) -> bool {
    let session = |process| {
        let mut session = 0;
        // SAFETY: `session` outlives the call.
        unsafe { ProcessIdToSessionId(process, &raw mut session) }.is_ok().then_some(session)
    };
    let mut server = 0;
    // SAFETY: `server` outlives the call, and the pipe is open.
    let known = unsafe { GetNamedPipeServerProcessId(pipe.0, &raw mut server) }.is_ok();
    known && session(server).is_some_and(|theirs| session(std::process::id()) == Some(theirs))
}

/// Answers the keyboards until it is dropped.
pub struct Server {
    stop: Arc<AtomicBool>,
    name: HSTRING,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Fails when another program answers for this folder already.
    pub fn start(
        folder: &Path,
        answer: impl Fn(&Question) -> Option<Answer> + Send + 'static,
    ) -> Result<Self> {
        let name = name(folder);
        let access = FILE_FLAGS_AND_ATTRIBUTES(
            PIPE_ACCESS_DUPLEX.0 | FILE_FLAG_OVERLAPPED.0 | FILE_FLAG_FIRST_PIPE_INSTANCE.0,
        );
        let kind = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
        let size = MOST_BYTES as u32;
        // SAFETY: the name outlives the call. Without other wishes only this person and the system may write.
        let pipe = unsafe { CreateNamedPipeW(&name, access, kind, 1, size, size, 0, None) };
        if pipe.is_invalid() {
            return Err(Error::from_thread());
        }
        let end = End::new(pipe)?;
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        let thread = std::thread::spawn(move || {
            while !stopped.load(Ordering::Acquire) {
                // SAFETY: see `End::step`.
                let connected = end.step(None, |s| unsafe { ConnectNamedPipe(end.pipe.0, Some(s)) });
                if stopped.load(Ordering::Acquire) {
                    break;
                }
                if connected.is_ok() {
                    let _ = reply(&end, &answer);
                } else {
                    std::thread::sleep(Duration::from_millis(10));
                }
                // SAFETY: only ends this conversation.
                let _ = unsafe { DisconnectNamedPipe(end.pipe.0) };
            }
        });
        Ok(Self { stop, name, thread: Some(thread) })
    }
}

fn reply(end: &End, answer: &impl Fn(&Question) -> Option<Answer>) -> Result<()> {
    let question = serde_json::from_str(&end.receive(PATIENCE)?).map_err(|_| Error::empty())?;
    let line = serde_json::to_string(&answer(&question)).map_err(|_| Error::empty())?;
    end.send(&line, PATIENCE)?;
    // Hanging up too early would throw the answer away. The keyboard hangs up when it has read it.
    let _ = end.receive(PATIENCE);
    Ok(())
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        // It waits for someone to connect, so connect.
        while self.thread.as_ref().is_some_and(|thread| !thread.is_finished()) {
            // SAFETY: the name outlives the call.
            let opened = unsafe {
                let flags = FILE_FLAGS_AND_ATTRIBUTES(SECURITY_SQOS_PRESENT.0 | SECURITY_IDENTIFICATION.0);
                CreateFileW(&self.name, GENERIC_READ.0, FILE_SHARE_NONE, None, OPEN_EXISTING, flags, None)
            };
            drop(opened.map(Owned));
            std::thread::sleep(Duration::from_millis(1));
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(5);

    fn question(typed: &str) -> Question {
        Question { lang: "en".into(), before: "caf\u{e9}\n ".into(), typed: typed.into(), is_word: false }
    }

    fn folder(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("lexidrift-link-{name}-{}", std::process::id()))
    }

    #[test]
    fn answers_many_programs_and_stops() {
        let folder = folder("many");
        assert!(ask(&folder, &question("teh"), LONG).is_err(), "nobody there");
        let server = Server::start(&folder, |q| {
            assert_eq!(q.before, "caf\u{e9}\n ");
            (q.typed != "none").then(|| Answer::Change(q.typed.to_uppercase()))
        })
        .unwrap();
        assert!(Server::start(&folder, |_| None).is_err(), "only one may answer");
        std::thread::scope(|all| {
            for i in 0..8 {
                let folder = &folder;
                all.spawn(move || {
                    for j in 0..25 {
                        let typed = format!("w{i}x{j}");
                        assert_eq!(
                            ask(folder, &question(&typed), LONG).unwrap(),
                            Some(Answer::Change(typed.to_uppercase()))
                        );
                    }
                });
            }
        });
        assert_eq!(ask(&folder, &question("none"), LONG).unwrap(), None);
        drop(server);
        assert!(ask(&folder, &question("teh"), LONG).is_err());
        drop(Server::start(&folder, |_| None).unwrap());
    }

    #[test]
    fn nobody_waits_for_a_slow_app() {
        let folder = folder("slow");
        let _server = Server::start(&folder, |_| {
            std::thread::sleep(Duration::from_millis(400));
            Some(Answer::Change("late".into()))
        })
        .unwrap();
        let started = Instant::now();
        assert!(ask(&folder, &question("teh"), Duration::from_millis(40)).is_err());
        assert!(ask(&folder, &question("teh"), Duration::from_millis(40)).is_err(), "still busy");
        assert!(started.elapsed() < Duration::from_millis(300), "{:?}", started.elapsed());
    }

    #[test]
    fn someone_who_says_nothing_or_nonsense_does_not_block_it() {
        let folder = folder("silent");
        let _server = Server::start(&folder, |_| Some(Answer::Change("the".into()))).unwrap();
        // SAFETY: as in `ask`.
        let open = || unsafe {
            let access = GENERIC_READ.0 | GENERIC_WRITE.0;
            let pipe = CreateFileW(
                &name(&folder),
                access,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                None,
            );
            End::new(pipe.unwrap()).unwrap()
        };
        let silent = open();
        assert_eq!(ask(&folder, &question("teh"), LONG).unwrap(), Some(Answer::Change("the".into())));
        drop(silent);
        std::thread::sleep(Duration::from_millis(20));
        let odd = open();
        odd.send("nonsense", LONG).unwrap();
        assert_eq!(ask(&folder, &question("teh"), LONG).unwrap(), Some(Answer::Change("the".into())));
    }
}
