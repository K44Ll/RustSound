use std::path::{Path, PathBuf};

use rustsound_core::{Track, VideoId};
use thiserror::Error;

/// Why a YouTube operation failed.
///
/// Variants are shaped for the user: the UI maps them to concrete recovery
/// actions ("install yt-dlp", "check your connection", "try another track").
#[derive(Debug, Error)]
pub enum YouTubeError {
    #[error("yt-dlp não foi encontrado. Instale-o ou defina RUSTSOUND_YTDLP.")]
    ToolNotFound,
    #[error("a pesquisa não retornou resultados para {0:?}")]
    NoResults(String),
    #[error("o vídeo {0} não está disponível")]
    Unavailable(String),
    #[error("rede indisponível ou bloqueada: {0}")]
    Network(String),
    #[error("saída inválida do yt-dlp: {0}")]
    InvalidOutput(String),
    #[error("falha ao executar o yt-dlp: {0}")]
    Process(String),
    #[error("formato de áudio não suportado: {0}. Tente outra faixa.")]
    UnsupportedFormat(String),
}

/// A resolved, directly playable audio URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamUrl {
    pub url: String,
    /// MIME type reported by the extractor, when known.
    pub mime: Option<String>,
}

/// Music discovery and resolution port.
///
/// Implementations must be `Send + Sync` because the application controller
/// runs them off the UI thread.
pub trait YouTubeGateway: Send + Sync {
    /// Searches YouTube Music/YouTube for `query`.
    ///
    /// # Errors
    ///
    /// Returns [`YouTubeError`] when the tool is missing or the response is unusable.
    fn search(&self, query: &str, limit: usize) -> Result<Vec<Track>, YouTubeError>;

    /// Resolves a direct audio stream URL.
    ///
    /// # Errors
    ///
    /// Returns [`YouTubeError`] when the track cannot be resolved.
    fn resolve_stream(&self, video_id: &VideoId) -> Result<StreamUrl, YouTubeError>;

    /// Downloads the best audio stream into `cache_dir`, returning the file path.
    ///
    /// # Errors
    ///
    /// Returns [`YouTubeError`] when the tool fails or produces no file.
    fn download_audio(&self, video_id: &VideoId, cache_dir: &Path)
    -> Result<PathBuf, YouTubeError>;
}
