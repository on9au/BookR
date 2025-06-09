//! Infrastructure level errors.

/// Repository error.
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    /// Sqlx-returned error.
    #[error("Database error: {0}")]
    Sql(#[from] sqlx::Error),

    /// Not found error.
    /// Propagated by update and delete operations. For find operations, use `Option<T>` to indicate absence.
    #[error("Not found")]
    NotFound,
}
