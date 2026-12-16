use std::path::PathBuf;

use crate::model::{PlaylistSummary, Track, VideoId};

/// Intent sent from the UI to the application controller.
#[derive(Debug, Clone)]
pub enum Command {
    /// Search YouTube for `query`, returning at most `limit` tracks.
    Search { query: String, limit: usize },
    /// Resolve, download and prepare a track for playback.
    PreparePlayback { track: Track },
    /// Restore the queue, current track and volume saved by the last run.
    LoadSession,
    /// Persist the queue, current track and volume for the next run.
    SaveSession {
        queue: Vec<VideoId>,
        current: Option<VideoId>,
        volume: f32,
    },
    /// List the playlists with their track counts.
    LoadPlaylists,
    /// Create an empty playlist named `name`.
    CreatePlaylist { name: String },
    /// Append a track to a playlist.
    AddToPlaylist { playlist_id: i64, video_id: VideoId },
    /// Replace the queue with a playlist and start playing it.
    PlayPlaylist { playlist_id: i64 },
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
    /// The playlist list, after a load or a mutation.
    Playlists {
        playlists: Vec<PlaylistSummary>,
    },
    /// A playlist was expanded and is ready to be played.
    PlaylistLoaded {
        name: String,
        tracks: Vec<Track>,
    },
    /// Restored session state. `tracks` only contains tracks still in the
    /// library; `current_index` points into it.
    SessionRestored {
        tracks: Vec<Track>,
        current_index: Option<usize>,
        volume: f32,
    },
    /// The session was written to the database.
    SessionSaved,
    /// A command failed. `context` is a short, user-facing operation name.
    Failed {
        context: String,
        message: String,
    },
}
