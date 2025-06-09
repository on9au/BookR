//! Infrastructure level errors.

/// Repository error.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    /// Sqlx-returned error.
    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    /// Not found error.
    #[error("Not found")]
    NotFound,

    /// Conflicting data error.
    #[error("Conflict: {0}")]
    Conflict(String),
}
