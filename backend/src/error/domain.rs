//! Domain level errors.

use super::ApiError;

/// Set Password Error.
#[derive(Debug, thiserror::Error)]
pub enum SetPasswordError {
    /// Password policy error. Transparent from `PasswordPolicyError`.
    #[error(transparent)]
    Policy(#[from] PasswordPolicyError),

    /// Password hash error. Transparent from `PasswordHashError`.
    #[error(transparent)]
    Hash(#[from] PasswordHashError),
}

impl ApiError for SetPasswordError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::Policy(e) => e.status_code(),
            Self::Hash(e) => e.status_code(),
        }
    }
}

/// Password Hash Value Object Error.
#[derive(Debug, thiserror::Error)]
pub enum PasswordHashError {
    /// Password hashing error.
    #[error("Password hashing error: {0}")]
    Hashing(String),
}

impl ApiError for PasswordHashError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::Hashing(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// Password Policy Error.
#[derive(Debug, thiserror::Error)]
pub enum PasswordPolicyError {
    /// Weak password error.
    #[error("Password is too weak (score: {score}/4): {warning:?}, suggestions: {suggestions:?}")]
    TooWeak {
        /// zxcvbn score.
        score: u8,
        /// Warning message.
        warning: Option<zxcvbn::feedback::Warning>,
        /// Suggestions to improve the password.
        suggestions: Vec<zxcvbn::feedback::Suggestion>,
    },

    /// Internal error, unexpected condition.
    #[error("Internal error: {0}")]
    InternalError(String),
}

impl ApiError for PasswordPolicyError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::TooWeak { .. } => axum::http::StatusCode::BAD_REQUEST,
            Self::InternalError(_) => axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// Booking domain error.
#[derive(Debug, thiserror::Error)]
pub enum BookingError {
    /// Invalid status transaction error.
    ///
    /// For example, when trying to approve an already approved booking.
    #[error("Invalid Status Transaction")]
    InvalidStatusTransaction,
}

impl ApiError for BookingError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::InvalidStatusTransaction => axum::http::StatusCode::BAD_REQUEST,
        }
    }
}

/// Time Slot domain error.
#[derive(Debug, thiserror::Error)]
pub enum TimeSlotError {
    /// Invalid time slot, start time must be before end time.
    #[error("Invalid Time Slot: Start time must be before end time")]
    InvalidTimeSlot,
}

impl ApiError for TimeSlotError {
    fn status_code(&self) -> axum::http::StatusCode {
        match self {
            Self::InvalidTimeSlot => axum::http::StatusCode::BAD_REQUEST,
        }
    }
}
