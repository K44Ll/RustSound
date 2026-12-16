use std::{path::Path, time::Duration};

/// Playback surface owned by the UI thread.
///
/// Implementations live in adapter crates (for example `rustsound-audio`);
/// the UI only sees this trait, so it never depends on an audio backend.
pub trait AudioControl {
    /// Stops whatever is playing and starts `path`.
    ///
    /// # Errors
    ///
    /// Returns a user-facing message when the file cannot be opened or decoded.
    fn play_file(&mut self, path: &Path) -> Result<(), String>;
    fn pause(&mut self);
    fn resume(&mut self);
    fn stop(&mut self);
    fn set_volume(&mut self, volume: f32);
    #[must_use]
    fn is_finished(&self) -> bool;
    #[must_use]
    fn position(&self) -> Duration;
}
