//! YouTube music source.
//!
//! The crate exposes the [`YouTubeGateway`] port and a `yt-dlp` adapter. The
//! search/stream extraction logic of YouTube is deliberately kept behind the
//! port: extractors break when YouTube changes, and the rest of RustSound must
//! not care which adapter is in use.

pub mod gateway;
pub mod ytdlp;

pub use gateway::{StreamUrl, YouTubeError, YouTubeGateway};
pub use ytdlp::{CommandOutput, CommandRunner, ProcessRunner, YtDlpGateway};
