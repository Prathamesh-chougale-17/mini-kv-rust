use thiserror::Error;

pub type Result<T> = std::result::Result<T, MemtableError>;

#[derive(Debug, Error)]
pub enum MemtableError {
    #[error("memtable is full")]
    Full,
    #[error("memtable is frozen")]
    Frozen,
    #[error("operation is not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("internal memtable error: {message}")]
    Internal { message: String },
}
