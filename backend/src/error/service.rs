//! Service level errors.

use super::{DomainError, RepositoryError};

/// Application error. Top level error type for the service and presentation layers.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Infrastructure error.
    #[error("Repository: {0}")]
    Infra(#[from] RepositoryError),

    /// Domain error.
    #[error("Domain: {0}")]
    Domain(#[from] DomainError),
}
