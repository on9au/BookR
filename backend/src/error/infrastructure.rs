//! Infrastructure level errors.

use super::{ApiError, AppError};

/// Repository error.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive] // prevents external use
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
    Internal(String),
}

impl ApiError for RepositoryError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::NotFound => axum::http::StatusCode::NOT_FOUND,
            Self::Internal(_) | Self::Sql(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// Extension for `Result<Option<T>, RepositoryError>` — typically used for *get* operations.
///
/// - `Ok(Some(value))` → returns `Ok(value)`
/// - `Ok(None)` → returns the provided `AppError` (usually `XNotFound`)
/// - `Err(_)` → converted to appropriate `AppError`
///
/// NOTE: `RepositoryError::NotFound` is **unexpected** here; your repo should return `Ok(None)` instead.
pub trait RepoOptionExt<T> {
    /// Maps a `Result<Option<T>, RepositoryError>` to a `Result<T, AppError>`.
    ///
    /// NOTE: `RepositoryError::NotFound` is treated as an internal logic bug and will return `AppError::Internal`.
    ///
    /// # Arguments
    /// - `not_found` - The `AppError` to return if the operation results in a `None` value.
    #[allow(clippy::missing_errors_doc)] // error is meant to be propagated anyways
    fn map_repo_none(self, not_found: AppError) -> Result<T, AppError>;
}

/// Extension for `Result<T, RepositoryError>` — used for *update/delete* operations
/// where `NotFound` is a valid error.
///
/// - `Ok(value)` → returns `Ok(value)`
/// - `Err(NotFound)` → returns the provided `AppError`
/// - `Err(Sql/Other)` → maps to `AppError::DbError` or `Internal`
pub trait RepoResultExt<T> {
    /// Maps a `Result<T, RepositoryError>` to a `Result<T, AppError>`.
    ///
    /// NOTE: For not found cases, if the repo operation returns an Option<T>,
    /// use `RepoOptionExt` instead UNLESS you want to manually handle None.
    ///
    /// # Arguments
    /// - `not_found` - The `AppError` to return if the operation results in a `NotFound` error.
    #[allow(clippy::missing_errors_doc)]
    fn map_repo(self, not_found: AppError) -> Result<T, AppError>;
}

/// Extension for `Result<T, RepositoryError>` — used for *insert/save* operations
/// where `NotFound` should **never** happen.
///
/// - `Ok(value)` → returns `Ok(value)`
/// - Any `Err` → maps to `AppError::DbError` or `Internal`
///
/// `RepositoryError::NotFound` is treated as a logic bug.
pub trait RepoInternalExt<T> {
    /// Maps a `Result<T, RepositoryError>` to a `Result<T, AppError>`.
    ///
    /// NOTE: This is used for internal operations where `NotFound` should never occur.
    /// If you expect `NotFound` or `Option<T>`, use `RepoResultExt` or `RepoOptionExt` instead.
    #[allow(clippy::missing_errors_doc)]
    fn map_repo_internal(self) -> Result<T, AppError>;
}

// Impl of the extension traits on RepositoryError types

impl<T> RepoOptionExt<T> for Result<Option<T>, RepositoryError> {
    fn map_repo_none(self, not_found: AppError) -> Result<T, AppError> {
        match self {
            Ok(Some(v)) => Ok(v),
            Ok(None) => Err(not_found),
            Err(RepositoryError::NotFound) => Err(AppError::Internal(
                "Unexpected NotFound error in Option-returning repo".into(),
            )),
            Err(RepositoryError::Sql(e)) => Err(AppError::DbError(e)),
            Err(RepositoryError::Internal(e)) => Err(AppError::Internal(e)),
        }
    }
}

impl<T> RepoResultExt<T> for Result<T, RepositoryError> {
    fn map_repo(self, not_found: AppError) -> Result<T, AppError> {
        match self {
            Ok(v) => Ok(v),
            Err(RepositoryError::NotFound) => Err(not_found),
            Err(RepositoryError::Sql(e)) => Err(AppError::DbError(e)),
            Err(RepositoryError::Internal(e)) => Err(AppError::Internal(e)),
        }
    }
}

impl<T> RepoInternalExt<T> for Result<T, RepositoryError> {
    fn map_repo_internal(self) -> Result<T, AppError> {
        match self {
            Ok(v) => Ok(v),
            Err(RepositoryError::NotFound) => Err(AppError::Internal(
                "Unexpected NotFound error in internal repo operation".into(),
            )),
            Err(RepositoryError::Sql(e)) => Err(AppError::DbError(e)),
            Err(RepositoryError::Internal(e)) => Err(AppError::Internal(e)),
        }
    }
}
