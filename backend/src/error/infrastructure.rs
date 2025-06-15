//! Infrastructure level errors.

use super::ApiError;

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

impl ApiError for RepositoryError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::Sql(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Self::NotFound => axum::http::StatusCode::NOT_FOUND,
        }
    }
}
