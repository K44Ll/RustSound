<<<<<<< HEAD
//! Screen sections of the desktop app.
//!
//! Each submodule owns the widgets of one surface and keeps the behaviour in
//! `RustSoundApp` untouched: it reads the same state and sends the same
//! commands, only the presentation changes.

pub mod library;
=======
//! Screen-level views composed from design tokens.
//!
//! Each module renders one region of the window and reads state from
//! [`crate::RustSoundApp`]; none of them owns services or spawns work.

pub mod player;
>>>>>>> agent/ui-desktop-player
