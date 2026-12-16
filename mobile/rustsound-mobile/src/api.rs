//! FFI surface scanned by `flutter_rust_bridge`.
//!
//! Keep these types plain: owned strings and vectors, no generics, no
//! lifetimes. The generated Dart bindings mirror them directly.

use std::sync::OnceLock;

use rustsound_core::Track;
use rustsound_youtube::InnertubeSearch;

/// One HTTP agent for the whole process: reusing it keeps connections and TLS
/// sessions alive between FFI calls.
fn innertube() -> &'static InnertubeSearch {
    static CLIENT: OnceLock<InnertubeSearch> = OnceLock::new();
    CLIENT.get_or_init(InnertubeSearch::new)
}

/// A track crossing the FFI boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MobileTrack {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub duration_secs: Option<u64>,
    pub thumbnail_url: Option<String>,
}

impl From<Track> for MobileTrack {
    fn from(track: Track) -> Self {
        Self {
            video_id: track.video_id.to_string(),
            title: track.title,
            artist: track.artist,
            duration_secs: track.duration_secs,
            thumbnail_url: track.thumbnail_url,
        }
    }
}

/// Searches YouTube through InnerTube (no external process).
///
/// # Errors
/// Returns a human-readable message intended for the mobile UI.
pub fn search(query: &str, limit: u32) -> Result<Vec<MobileTrack>, String> {
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    innertube()
        .search(query, limit)
        .map(|tracks| tracks.into_iter().map(MobileTrack::from).collect())
        .map_err(|err| format!("falha na busca: {err}"))
}

/// A resolved audio stream for the mobile player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MobileStream {
    pub url: String,
    pub mime: Option<String>,
}

/// Resolves a direct audio stream URL for `video_id`.
///
/// # Errors
/// Returns a human-readable message when the video is unplayable, the network
/// fails, or only ciphered URLs are available.
pub fn resolve_stream(video_id: &str) -> Result<MobileStream, String> {
    let id = rustsound_core::VideoId::parse(video_id).map_err(|err| err.to_string())?;
    innertube()
        .resolve_audio_stream(&id)
        .map(|stream| MobileStream {
            url: stream.url,
            mime: stream.mime,
        })
        .map_err(|err| err.to_string())
}

/// Formats a duration for the mobile list (`m:ss` / `h:mm:ss`).
#[must_use]
pub fn format_duration(total_secs: u64) -> String {
    let (hours, minutes, secs) = (total_secs / 3600, (total_secs % 3600) / 60, total_secs % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_are_formatted_for_the_mobile_list() {
        assert_eq!(format_duration(5), "0:05");
        assert_eq!(format_duration(65), "1:05");
        assert_eq!(format_duration(3661), "1:01:01");
    }

    #[test]
    fn tracks_convert_across_the_boundary() {
        let track = Track::new(
            rustsound_core::VideoId::parse("dQw4w9WgXcQ").unwrap(),
            "Título",
            "Artista",
        );
        let mobile = MobileTrack::from(track);
        assert_eq!(mobile.video_id, "dQw4w9WgXcQ");
        assert_eq!(mobile.title, "Título");
        assert_eq!(mobile.duration_secs, None);
    }
}
