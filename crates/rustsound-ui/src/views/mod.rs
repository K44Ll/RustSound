//! Screen sections of the desktop app.
//!
//! Each submodule owns the widgets of one surface and keeps the behaviour in
//! `RustSoundApp` untouched: it reads the same state and sends the same
//! commands, only the presentation changes.

pub mod library;
pub mod navigation;
pub mod player;
pub mod settings;
