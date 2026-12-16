use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::CoreError;

/// A YouTube video identifier.
///
/// YouTube ids are 11 characters from `[A-Za-z0-9_-]`. Keeping the invariant in
/// the type means a malformed id can never reach a URL or a command line.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct VideoId(String);

impl VideoId {
    /// Parses and validates a YouTube video id.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::InvalidVideoId`] when the id is not 11 valid chars.
    pub fn parse(value: impl Into<String>) -> Result<Self, CoreError> {
        let value = value.into();
        let valid_len = value.len() == 11;
        let valid_chars = value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if valid_len && valid_chars {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidVideoId(value))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for VideoId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for VideoId {
    type Error = CoreError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

impl From<VideoId> for String {
    fn from(value: VideoId) -> Self {
        value.0
    }
}

/// A playable track as shown to the user.
///
/// `artist` and `album` are display strings: YouTube does not expose a
/// canonical music database, so they may come from the channel name or from
/// YouTube Music metadata when available.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub video_id: VideoId,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration_secs: Option<u64>,
    pub thumbnail_url: Option<String>,
}

impl Track {
    #[must_use]
    pub fn new(video_id: VideoId, title: impl Into<String>, artist: impl Into<String>) -> Self {
        Self {
            video_id,
            title: title.into(),
            artist: artist.into(),
            album: None,
            duration_secs: None,
            thumbnail_url: None,
        }
    }

    /// Human-readable duration (`m:ss` or `h:mm:ss`), when known.
    #[must_use]
    pub fn duration_label(&self) -> Option<String> {
        let total = self.duration_secs?;
        let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
        Some(if h > 0 {
            format!("{h}:{m:02}:{s:02}")
        } else {
            format!("{m}:{s:02}")
        })
    }
}

/// Lightweight playlist row shown in the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistSummary {
    pub id: i64,
    pub name: String,
    pub track_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_real_youtube_id() {
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        assert_eq!(id.as_str(), "dQw4w9WgXcQ");
    }

    #[test]
    fn rejects_short_ids() {
        assert!(VideoId::parse("abc").is_err());
    }

    #[test]
    fn rejects_path_traversal_and_spaces() {
        assert!(VideoId::parse("../../etc/pa").is_err());
        assert!(VideoId::parse("dQw4w9WgXc ").is_err());
    }

    #[test]
    fn serde_roundtrip_keeps_the_invariant() {
        let id = VideoId::parse("dQw4w9WgXcQ").unwrap();
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, "\"dQw4w9WgXcQ\"");
        let back: VideoId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
        assert!(serde_json::from_str::<VideoId>("\"bad\"").is_err());
    }

    #[test]
    fn duration_is_formatted_for_humans() {
        let mut track = Track::new(VideoId::parse("dQw4w9WgXcQ").unwrap(), "T", "A");
        track.duration_secs = Some(65);
        assert_eq!(track.duration_label().as_deref(), Some("1:05"));
        track.duration_secs = Some(3661);
        assert_eq!(track.duration_label().as_deref(), Some("1:01:01"));
    }
}
