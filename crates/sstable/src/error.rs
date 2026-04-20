use thiserror::Error;

pub type Result<T> = std::result::Result<T, SstableError>;

#[derive(Debug, Error)]
pub enum SstableError {
    #[error("sstable is not available")]
    Unavailable,
    #[error("sstable checksum validation failed")]
    ChecksumMismatch,
    #[error("operation is not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("internal sstable error: {message}")]
    Internal { message: String },
}
