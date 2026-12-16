use thiserror::Error;

/// Errors originating in the pure domain.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("invalid YouTube video id: {0:?}")]
    InvalidVideoId(String),
}
