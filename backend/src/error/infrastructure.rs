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

    /// Internal error.
    /// Should not have reached.
    #[error("Internal error")]
    Internal,
}

impl ApiError for RepositoryError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::NotFound => axum::http::StatusCode::NOT_FOUND,
            Self::Internal | Self::Sql(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
