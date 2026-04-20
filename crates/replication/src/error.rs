use thiserror::Error;

pub type Result<T> = std::result::Result<T, ReplicationError>;

#[derive(Debug, Error)]
pub enum ReplicationError {
    #[error("replication subsystem is not initialized")]
    NotInitialized,
    #[error("transport is unavailable")]
    TransportUnavailable,
    #[error("operation is not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("internal replication error: {message}")]
    Internal { message: String },
}
