//! What reaches the app from outside its window: the icon by the clock, and being started a second time.

use crate::app::Message;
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

/// `false` when LexiDrift already runs with this data folder. That one then shows its window.
pub fn is_first(dir: &Path) -> bool {
    let mut hasher = DefaultHasher::new();
    std::path::absolute(dir).unwrap_or_else(|_| dir.to_owned()).hash(&mut hasher);
    let name = HSTRING::from(format!("Local\\LexiDrift-{:016x}", hasher.finish()));
    // SAFETY: plain calls; the name outlives them. The signal stays open until the app ends.
    let (signal, exists) = unsafe {
        let Ok(signal) = CreateEventW(None, false, false, &name) else { return true };
        (signal, GetLastError() == ERROR_ALREADY_EXISTS)
    };
    if exists {
        // SAFETY: the handle is ours. Without the first call Windows would not let the other one come forward.
        unsafe {
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            let _ = SetEvent(signal);
        }
        return false;
    }
    let signal = signal.0 as usize;
    std::thread::spawn(move || {
        // SAFETY: the handle is never closed, so it stays valid here.
        while unsafe { WaitForSingleObject(HANDLE(signal as *mut _), INFINITE) }.0 == 0 {
            send(Message::ShowWindow);
        }
    });
    true
}
