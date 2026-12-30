//! What reaches the app from outside its window: the icon by the clock, and being started a second time.

use crate::app::{Message, Place};
use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use iced::futures::{Stream, StreamExt, stream};
use iced::{Subscription, futures::stream::BoxStream};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, SetEvent, WaitForSingleObject};
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
use windows::core::HSTRING;

type Post = (UnboundedSender<Message>, Mutex<Option<UnboundedReceiver<Message>>>);

static POST: LazyLock<Post> = LazyLock::new(|| {
    let (sender, receiver) = unbounded();
    (sender, Mutex::new(Some(receiver)))
});

/// Hands a message to the app from any thread.
pub fn send(message: Message) {
    let _ = POST.0.unbounded_send(message);
}

pub fn messages() -> Subscription<Message> {
    Subscription::run(receive)
}

fn receive() -> impl Stream<Item = Message> {
    let receiver = POST.1.lock().ok().and_then(|mut slot| slot.take());
    receiver.map_or_else(|| stream::pending().boxed(), |r| -> BoxStream<'static, Message> { r.boxed() })
}

/// `false` when LexiDrift already runs with this data folder. That one then shows its window, or this screen.
pub fn is_first(dir: &Path, place: Option<Place>) -> bool {
    let mut hasher = DefaultHasher::new();
    std::path::absolute(dir).unwrap_or_else(|_| dir.to_owned()).hash(&mut hasher);
    let name = format!("Local\\LexiDrift-{:016x}", hasher.finish());
    // One signal for each thing another start can ask for.
    let (Some((window, exists)), Some((pad, _))) = (signal(&name), signal(&format!("{name}-pad"))) else {
        return true;
    };
    if exists {
        // SAFETY: the handles are ours. Without the first call Windows would not let the other one come forward.
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            let _ = SetEvent(if place == Some(Place::Pad) { pad } else { window });
        }
        return false;
    }
    on_signal(window, Message::ShowWindow);
    on_signal(pad, Message::Go(Place::Pad));
    true
}

/// Opens a signal that stays until the app ends, and says whether another start had made it.
fn signal(name: &str) -> Option<(HANDLE, bool)> {
    let name = HSTRING::from(name);
    // SAFETY: plain calls; the name outlives them.
    unsafe {
        let signal = CreateEventW(None, false, false, &name).ok()?;
        Some((signal, GetLastError() == ERROR_ALREADY_EXISTS))
    }
}

fn on_signal(signal: HANDLE, message: Message) {
    let signal = signal.0 as usize;
    std::thread::spawn(move || {
        // SAFETY: the handle is never closed, so it stays valid here.
        while unsafe { WaitForSingleObject(HANDLE(signal as *mut _), INFINITE) }.0 == 0 {
            send(message.clone());
        }
    });
}
