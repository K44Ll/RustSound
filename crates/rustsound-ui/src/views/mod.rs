//! Screen-level views composed from design tokens.
//!
//! Each module renders one region of the window and reads state from
//! [`crate::RustSoundApp`]; none of them owns services or spawns work.

pub mod player;
