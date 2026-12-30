#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("read {path}: {message}")]
    Read { path: String, message: String },
    #[error("failed to decode: {0}")]
    Decode(String),
    #[error("no track is loaded")]
    NoTrack,
    #[error("seek to {position:.1}s failed: {message}")]
    Seek { position: f64, message: String },
    #[error("{0}")]
    Device(String),
    #[error("a newer load replaced this one")]
    Superseded,
    #[error("audio task failed: {0}")]
    Task(String),
}
