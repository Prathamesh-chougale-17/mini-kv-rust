use thiserror::Error;

pub type Result<T> = std::result::Result<T, StorageError>;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("storage engine is not initialized")]
    NotInitialized,
    #[error("storage backend is unavailable")]
    Unavailable,
    #[error("operation is not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("internal storage error: {message}")]
    Internal { message: String },
}
