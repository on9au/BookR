//! Service/App level errors.
//!
//! Returned by service methods, and propagated to the presentation layer.

use axum::{Json, body::Body, http::StatusCode, response::IntoResponse};

use super::{
    ApiError, BookingError, PasswordHashError, PasswordPolicyError, SetPasswordError, TimeSlotError,
};

/// Application-level error type.
///
/// Used in service and application layers.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    // Domain-level errors (transparent)
    /// Booking domain errors.
    #[error(transparent)]
    Booking(#[from] BookingError),

    /// Time slot domain errors.
    #[error(transparent)]
    TimeSlot(#[from] TimeSlotError),

    /// Set password domain errors.
    #[error(transparent)]
    SetPassword(#[from] SetPasswordError),

    /// Password policy domain errors.
    #[error(transparent)]
    PasswordPolicy(#[from] PasswordPolicyError),

    /// Password hash domain errors.
    #[error(transparent)]
    PasswordHash(#[from] PasswordHashError),

    /// Booking not found.
    #[error("Booking not found")]
    BookingNotFound,

    /// Condition not found.
    #[error("Condition not found")]
    ConditionNotFound,

    /// Room not found.
    #[error("Room not found")]
    RoomNotFound,

    /// Settings not found.
    #[error("Settings not found")]
    SettingsNotFound,

    /// Temporary Lock not found.
    #[error("Temporary Lock not found")]
    TemporaryLockNotFound,

    /// Time slot not found.
    #[error("Time slot not found")]
    TimeSlotNotFound,

    /// User not found.
    #[error("User not found")]
    UserNotFound,

    /// Temporary Lock expired.
    #[error("Temporary Lock expired")]
    TemporaryLockExpired,

    /// Temporary Lock date is too far in the future.
    #[error("Temporary Lock is too far in the future")]
    TemporaryLockDateTooFarInFuture,

    /// Temporary Lock weekly limit exceeded.
    #[error(
        "You have too many bookings for this week. Please cancel some before creating new ones."
    )]
    TemporaryLockWeeklyLimitExceeded,

    /// Temporary Lock daily limit exceeded.
    #[error("You have too many bookings for this day. Please cancel some or try a different day.")]
    TemporaryLockDailyLimitExceeded,

    /// Temporary Lock conflicts with an existing booking or lock.
    #[error("Temporary Lock conflicts with an existing booking or lock")]
    TemporaryLockConflict,

    /// `SQLx` database error.
    #[error("Database error: {0}")]
    DbError(#[from] sqlx::Error),

    /// Unauthorized access error.
    /// Use this if the user is not authenticated at all.
    #[error("Unauthorized: You must be logged in to perform this action")]
    Unauthorized,

    /// Forbidden access error.
    /// Use this if the user is authenticated but does not have permission to perform the action.
    #[error("Forbidden: You do not have permission to perform this action")]
    Forbidden,

    /// Invalid credentials error.
    #[error("Incorrect username or password")]
    InvalidCredentials,

    /// User already exists conflict error.
    #[error("User already exists with the same username")]
    UserAlreadyExists,

    /// Internal server error.
    #[error("Internal server error")]
    Internal(String),
}

/// Error response for the API.
///
/// This is returned when an error occurs in the application.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct ErrorResponse {
    error: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::http::Response<Body> {
        let (status, message) = match &self {
            Self::Booking(e) => (e.status_code(), e.to_string()),
            Self::TimeSlot(e) => (e.status_code(), e.to_string()),
            Self::SetPassword(e) => (e.status_code(), e.to_string()),
            Self::PasswordPolicy(e) => (e.status_code(), e.to_string()),
            Self::PasswordHash(e) => (e.status_code(), e.to_string()),
            Self::BookingNotFound => (StatusCode::NOT_FOUND, Self::BookingNotFound.to_string()),
            Self::ConditionNotFound => (StatusCode::NOT_FOUND, Self::ConditionNotFound.to_string()),
            Self::RoomNotFound => (StatusCode::NOT_FOUND, Self::RoomNotFound.to_string()),
            Self::SettingsNotFound => (StatusCode::NOT_FOUND, Self::SettingsNotFound.to_string()),
            Self::TemporaryLockNotFound => (
                StatusCode::NOT_FOUND,
                Self::TemporaryLockNotFound.to_string(),
            ),
            Self::TimeSlotNotFound => (StatusCode::NOT_FOUND, Self::TimeSlotNotFound.to_string()),
            Self::UserNotFound => (StatusCode::NOT_FOUND, Self::UserNotFound.to_string()),
            Self::TemporaryLockExpired => {
                (StatusCode::GONE, Self::TemporaryLockExpired.to_string())
            }
            Self::TemporaryLockDateTooFarInFuture => (
                StatusCode::BAD_REQUEST,
                Self::TemporaryLockDateTooFarInFuture.to_string(),
            ),
            Self::TemporaryLockWeeklyLimitExceeded => (
                StatusCode::FORBIDDEN,
                Self::TemporaryLockWeeklyLimitExceeded.to_string(),
            ),
            Self::TemporaryLockDailyLimitExceeded => (
                StatusCode::FORBIDDEN,
                Self::TemporaryLockDailyLimitExceeded.to_string(),
            ),
            Self::TemporaryLockConflict => (
                StatusCode::CONFLICT,
                Self::TemporaryLockConflict.to_string(),
            ),
            Self::DbError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, Self::Unauthorized.to_string()),
            Self::Forbidden => (StatusCode::FORBIDDEN, Self::Forbidden.to_string()),
            Self::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                Self::InvalidCredentials.to_string(),
            ),
            Self::UserAlreadyExists => (StatusCode::CONFLICT, Self::UserAlreadyExists.to_string()),
            Self::Internal(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
        };

        (status, Json(ErrorResponse { error: message })).into_response()
    }
}
