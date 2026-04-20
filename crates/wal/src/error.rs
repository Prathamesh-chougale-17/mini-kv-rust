use thiserror::Error;

pub type Result<T> = std::result::Result<T, WalError>;

#[derive(Debug, Error)]
pub enum WalError {
    #[error("write-ahead log is not initialized")]
    NotInitialized,
    #[error("write-ahead log segment is full")]
    SegmentFull,
    #[error("operation is not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("internal wal error: {message}")]
    Internal { message: String },
}
