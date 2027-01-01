//! The LexiDrift keyboard for Windows: a text service, loaded by Windows into each program while the
//! person has it chosen in the language list.
//!
//! It runs inside other people's programs. So it never panics out of a call, never waits, and lets the key
//! do what it always does whenever something is unsure.
#![cfg(windows)]
// The linker wants the four functions in `server.rs` marked private. That changes nothing for Windows.
#![allow(linker_messages)]

mod bubble;
mod counter;
mod files;
mod model;
mod server;
pub mod service;
pub mod setup;
mod text;

pub use files::standard_folder;
