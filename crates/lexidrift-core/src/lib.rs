//! The part of LexiDrift every interface shares: desktop, mobile and web.
//!
//! Nothing here reads a clock, touches a file, opens a window or starts a thread. An interface
//! passes in key events with their times, and gets back text to show and records to save. That is
//! what lets the same code run natively and as WebAssembly.

pub mod align;
pub mod analyze;
pub mod correct;
pub mod feedback;
pub mod keyboard;
pub mod layout;
pub mod live;
pub mod map;
pub mod plan;
pub mod profile;
pub mod record;
pub mod rng;
pub mod score;
pub mod speed;
pub mod stats;
pub mod text;
pub mod theme;
pub mod trial;
pub mod usage;
