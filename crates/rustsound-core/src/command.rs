use std::path::PathBuf;

use crate::model::Track;

/// Intent sent from the UI to the application controller.
#[derive(Debug, Clone)]
pub enum Command {
    /// Search YouTube for `query`, returning at most `limit` tracks.
    Search { query: String, limit: usize },
    /// Resolve, download and prepare a track for playback.
    PreparePlayback { track: Track },
}

/// Outcome sent from the controller back to the UI.
#[derive(Debug, Clone)]
pub enum Event {
    SearchResults {
        query: String,
        tracks: Vec<Track>,
    },
    /// A track is decoded to a local file and ready to be played.
    PlaybackReady {
        track: Track,
        path: PathBuf,
    },
    /// A command failed. `context` is a short, user-facing operation name.
    Failed {
        context: String,
        message: String,
    },
}
