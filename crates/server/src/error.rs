use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("configuration error: {message}")]
    Configuration { message: String },
    #[error("dependency wiring error: {message}")]
    Dependency { message: String },
    #[error("server lifecycle error: {message}")]
    Lifecycle { message: String },
}
