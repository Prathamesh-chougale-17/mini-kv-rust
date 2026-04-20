use thiserror::Error;

pub type Result<T> = std::result::Result<T, QueryError>;

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("invalid query: {message}")]
    Invalid { message: String },
    #[error("query planner rejected the statement")]
    PlanningFailed,
    #[error("query execution failed")]
    ExecutionFailed,
    #[error("operation is not implemented: {0}")]
    NotImplemented(&'static str),
}
