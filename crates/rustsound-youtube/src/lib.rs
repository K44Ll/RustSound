//! YouTube music source.
//!
//! The crate exposes the [`YouTubeGateway`] port and a `yt-dlp` adapter. The
//! search/stream extraction logic of YouTube is deliberately kept behind the
//! port: extractors break when YouTube changes, and the rest of RustSound must
//! not care which adapter is in use.
//!
//! Two independent adapters live here:
//!
//! - [`InnertubeSearch`]: pure-Rust search through YouTube's InnerTube API.
//! - [`YtDlpGateway`]: external `yt-dlp` process used to resolve and download
//!   audio. InnerTube search does not replace it; playback still depends on
//!   `yt-dlp`.

pub mod gateway;
pub mod innertube;
pub mod ytdlp;

pub use gateway::{StreamUrl, YouTubeError, YouTubeGateway};
pub use innertube::{InnertubeSearch, parse_duration, parse_search_response};
pub use ytdlp::{CommandOutput, CommandRunner, ProcessRunner, YtDlpGateway};
