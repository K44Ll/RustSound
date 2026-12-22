//! Screen modules. Each module owns one region of the app shell and talks to
//! the rest only through [`crate::RustSoundApp`] state and the existing
//! `Command`/`Event` channel.

pub mod navigation;
