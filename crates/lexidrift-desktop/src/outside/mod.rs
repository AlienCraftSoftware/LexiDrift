//! What passes between the app and the world outside its window: the icon by the clock, being started a second time,
//! and the message when it has to stop.

#[cfg(windows)]
mod second_start;
#[cfg(windows)]
pub use second_start::is_first;

pub mod trouble;

use crate::app::Message;
use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use iced::futures::{Stream, StreamExt, stream};
use iced::{Subscription, futures::stream::BoxStream};
use std::sync::{LazyLock, Mutex};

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

/// Only Windows can tell yet. Elsewhere a second start opens a second window.
#[cfg(not(windows))]
pub fn is_first(_: &std::path::Path, _: Option<crate::app::Place>) -> bool {
    true
}
