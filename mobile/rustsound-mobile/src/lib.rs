//! Rust core for the Android app.
//!
//! The Flutter shell talks to this crate through `flutter_rust_bridge`.
//! [`api`] is the only module scanned by the codegen; everything else stays a
//! normal Rust API. Reuses `rustsound-core` (domain) and `rustsound-youtube`
//! (InnerTube search).

// Generated code: not ours to style, and it legitimately needs `unsafe`.
#[allow(
    unsafe_code,
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo
)]
mod frb_generated; /* AUTO INJECTED BY flutter_rust_bridge. This line may not be accurate, and you can change it according to your needs. */

pub mod api;

pub use api::{MobileTrack, format_duration, search};
