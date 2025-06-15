//! Conains all error types used in the backend.

mod domain;
mod infrastructure;
mod service;

use axum::http::StatusCode;
pub use domain::*;
pub use infrastructure::*;
pub use service::*;

/// API Error trait. Used for error variants to return a proper HTTP status code.
pub trait ApiError {
    /// Returns the HTTP status code for the error.
    fn status_code(&self) -> StatusCode;
}
