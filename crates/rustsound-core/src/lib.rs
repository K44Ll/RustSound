//! Pure domain types for RustSound.
//!
//! This crate owns the vocabulary shared by every other crate: tracks,
//! identifiers, the playback queue, commands and events. It performs no I/O
//! and knows nothing about egui, SQLite, YouTube or the operating system.

pub mod command;
pub mod control;
pub mod error;
pub mod model;
pub mod queue;

pub use command::{Command, Event};
pub use control::AudioControl;
pub use error::CoreError;
pub use model::{Track, VideoId};
pub use queue::{Queue, Repeat};
