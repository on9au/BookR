//! Service level errors.

use axum::{Json, body::Body, http::StatusCode, response::IntoResponse};

use crate::domain;

use super::{ApiError, BookingError, PasswordHashError, RepositoryError, SetPasswordError};

/// Application error. Top level error type for the service and presentation layers.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Admin services error.
    #[error("Admin error: {0}")]
    Admin(#[from] AdminServiceError),

    /// Authentication service error.
    #[error("Authentication error: {0}")]
    Auth(#[from] AuthServiceError),

    /// Availability service error.
    #[error("Availability error: {0}")]
    Availability(#[from] AvailabilityServiceError),

    /// Booking service error.
    #[error("Booking error: {0}")]
    Booking(#[from] BookingServiceError),

    /// Condition service error.
    #[error("Condition error: {0}")]
    Condition(#[from] ConditionServiceError),

    /// Room service error.
    #[error("Room error: {0}")]
    Room(#[from] RoomServiceError),

    /// Lock service error.
    #[error("Lock error: {0}")]
    Lock(#[from] TemporaryLockServiceError),

    /// Settings service error.
    #[error("Settings error: {0}")]
    Settings(#[from] SettingsServiceError),

    /// Time slot service error.
    #[error("Time slot error: {0}")]
    TimeSlot(#[from] TimeSlotServiceError),

    /// Unauthorized error. Typically should not happen, as this is handled by the auth layer.
    /// If this happens, it indicates a bug in `axum_login` or the application logic.
    #[error("Unauthorized. Try logging in again.")]
    Unauthorized,

    /// Internal error ([`anyhow::Error`]).
    #[error("Internal server error")]
    Internal(#[from] anyhow::Error),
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
            Self::Auth(err) => (err.status_code(), err.to_string()),
            Self::Admin(err) => (err.status_code(), err.to_string()),
            Self::Availability(err) => (err.status_code(), err.to_string()),
            Self::Booking(err) => (err.status_code(), err.to_string()),
            Self::Condition(err) => (err.status_code(), err.to_string()),
            Self::Lock(err) => (err.status_code(), err.to_string()),
            Self::Room(err) => (err.status_code(), err.to_string()),
            Self::Settings(err) => (err.status_code(), err.to_string()),
            Self::TimeSlot(err) => (err.status_code(), err.to_string()),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, Self::Unauthorized.to_string()),
            Self::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Self::Unauthorized.to_string(),
            ),
        };

        (status, Json(ErrorResponse { error: message })).into_response()
    }
}

/// Admin service error.
#[derive(Debug, thiserror::Error)]
pub enum AdminServiceError {
    /// Booking not found error.
    #[error("Booking not found: {0}")]
    BookingNotFound(domain::BookingId),

    /// User not found error.
    #[error("User not found: {0}")]
    UserNotFound(domain::UserId),

    /// Room not found error.
    #[error("Room not found: {0}")]
    RoomNotFound(domain::RoomId),

    /// Time slot not found error.
    #[error("Time slot not found: {0}")]
    TimeSlotNotFound(domain::TimeId),

    /// Condition not found error.
    #[error("Condition not found: {0}")]
    ConditionNotFound(domain::ConditionId),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),

    /// Booking Domain error.
    #[error(transparent)]
    Domain(#[from] BookingError),

    /// Password Set error.
    #[error(transparent)]
    PasswordSetError(#[from] SetPasswordError),
}

impl ApiError for AdminServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::RoomNotFound(_)
            | Self::UserNotFound(_)
            | Self::BookingNotFound(_)
            | Self::TimeSlotNotFound(_)
            | Self::ConditionNotFound(_) => StatusCode::NOT_FOUND,
            Self::Database(e) => e.status_code(),
            Self::Domain(e) => e.status_code(),
            Self::PasswordSetError(e) => e.status_code(),
        }
    }
}

/// Auth service error.
#[derive(Debug, thiserror::Error)]
pub enum AuthServiceError {
    /// Invalid credentials error.
    #[error("Invalid username or password")]
    InvalidCredentials,

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),

    /// Password hashing error.
    #[error(transparent)]
    PasswordHashing(#[from] PasswordHashError),

    /// User not found error.
    #[error("User not found: {0}")]
    UserNotFound(domain::UserId),

    /// User already exists error.
    #[error("User already exists: {0}")]
    UserAlreadyExists(domain::UserId),

    /// Password Set error.
    #[error(transparent)]
    PasswordSetError(#[from] SetPasswordError),
}

impl ApiError for AuthServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::InvalidCredentials => StatusCode::UNAUTHORIZED,
            Self::Database(e) => e.status_code(),
            Self::PasswordHashing(e) => e.status_code(),
            Self::UserNotFound(_) => StatusCode::NOT_FOUND,
            Self::UserAlreadyExists(_) => StatusCode::CONFLICT,
            Self::PasswordSetError(e) => e.status_code(),
        }
    }
}

/// Availability service error.
#[derive(Debug, thiserror::Error)]
pub enum AvailabilityServiceError {
    /// Room not found error.
    #[error("Room not found: {0}")]
    RoomNotFound(domain::RoomId),

    /// Date not found error.
    #[error("Date not found: {0}")]
    DateNotFound(domain::BookingDate),

    /// Time slot not found error.
    #[error("Time slot not found: {0}")]
    TimeSlotNotFound(domain::TimeId),

    /// Settings service error.
    #[error("Settings service error: {0}")]
    Settings(#[from] SettingsServiceError),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),

    /// Internal error.
    #[error("Internal server error.")]
    Internal,
}

impl ApiError for AvailabilityServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::RoomNotFound(_) | Self::DateNotFound(_) | Self::TimeSlotNotFound(_) => {
                StatusCode::NOT_FOUND
            }
            Self::Settings(e) => e.status_code(),
            Self::Database(e) => e.status_code(),
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// Booking service error.
#[derive(Debug, thiserror::Error)]
pub enum BookingServiceError {
    /// Booking not found error.
    #[error("Booking not found: {0}")]
    BookingNotFound(domain::BookingId),

    /// Temporary lock not found error.
    #[error("Temporary lock not found: {0}")]
    TemporaryLockNotFound(domain::LockId),

    /// The temporary lock has expired.
    #[error("Temporary lock with ID {0} has expired")]
    TemporaryLockExpired(domain::LockId),

    /// Unauthorized. User does not own the booking.
    ///
    /// - `user_id`: The ID of the user trying to access the booking.
    /// - `booking_id`: The ID of the booking being canceled.
    // Side note, admins should use AdminService instead.
    #[error("User {0} is not authorized to cancel booking {1}")]
    BookingUnauthorized(domain::UserId, domain::BookingId),

    /// Unauthorized. User does not own the temporary lock.
    ///
    /// - `user_id`: The ID of the user trying to access the booking.
    /// - `lock_id`: The ID of the temporary lock being accessed.
    ///
    /// Side note, admins should use `AdminService` instead.
    #[error("User {0} is not authorized to access lock {1}")]
    TemporaryLockUnauthorized(domain::UserId, domain::LockId),

    /// Settings service error.
    #[error("Settings service error: {0}")]
    Settings(#[from] SettingsServiceError),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),

    /// Booking Domain error.
    #[error(transparent)]
    Domain(#[from] BookingError),
}

impl ApiError for BookingServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::BookingNotFound(_) | Self::TemporaryLockNotFound(_) => StatusCode::NOT_FOUND,
            Self::TemporaryLockExpired(_) => StatusCode::GONE,
            Self::BookingUnauthorized(_, _) | Self::TemporaryLockUnauthorized(_, _) => {
                StatusCode::FORBIDDEN
            }
            Self::Settings(e) => e.status_code(),
            Self::Database(e) => e.status_code(),
            Self::Domain(e) => e.status_code(),
        }
    }
}

/// Condition service error.
#[derive(Debug, thiserror::Error)]
pub enum ConditionServiceError {
    /// Condition not found error.
    #[error("Condition not found: {0}")]
    ConditionNotFound(domain::ConditionId),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),
}

impl ApiError for ConditionServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::ConditionNotFound(_) => StatusCode::NOT_FOUND,
            Self::Database(e) => e.status_code(),
        }
    }
}

/// Room service error.
#[derive(Debug, thiserror::Error)]
pub enum RoomServiceError {
    /// Room not found error.
    #[error("Room not found: {0}")]
    RoomNotFound(domain::RoomId),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),
}

impl ApiError for RoomServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::RoomNotFound(_) => StatusCode::NOT_FOUND,
            Self::Database(e) => e.status_code(),
        }
    }
}

/// Temporary lock service error.
#[derive(Debug, thiserror::Error)]
pub enum TemporaryLockServiceError {
    /// Temporary lock not found error.
    #[error("Temporary lock not found: {0}")]
    TemporaryLockNotFound(domain::LockId),

    /// Time slot not found error.
    #[error("Time slot not found: {0}")]
    TimeSlotNotFound(domain::TimeId),

    /// Room not found error.
    #[error("Room not found: {0}")]
    RoomNotFound(domain::RoomId),

    /// Max bookings within a week's time exceeded.
    #[error(
        "Max bookings exceeded for this week. Try cancelling an existing booking in this week."
    )]
    WeeklyLimitExceeded,

    /// Max bookings within a day's time exceeded.
    #[error("Max bookings exceeded for this day. Try cancelling an existing booking for this day.")]
    DailyLimitExceeded,

    /// Date too far in the future.
    #[error("Date too far in the future. Try booking a date earlier.")]
    DateTooFarInFuture,

    /// Conflict error. The lock conflicts with an existing booking or lock.
    #[error("Conflict: The lock conflicts with an existing booking or lock")]
    Conflict,

    /// Unauthorized. User does not own the lock.
    ///
    /// - `user_id`: The ID of the user trying to access the booking.
    /// - `lock_id`: The ID of the lock being accessed.
    // Side note, admins should use AdminService instead.
    #[error("User {0} is not authorized to access lock {1}")]
    Unauthorized(domain::UserId, domain::LockId),

    /// Lock has either expired or no longer exists in the database.
    #[error("Lock not found or expired: {0}")]
    NotFound(domain::LockId),

    /// Lock has expired.
    #[error("Lock with ID {0} has expired")]
    Expired(domain::LockId),

    ///  One or more fields are no longer valid. The room or time slot may have been changed/deleted.
    #[error(
        "One or more fields are no longer valid. The room or time slot may have been changed/deleted."
    )]
    InvalidLock,

    /// Settings service error.
    #[error("Settings service error: {0}")]
    Settings(#[from] SettingsServiceError),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),
}

impl ApiError for TemporaryLockServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::Conflict => StatusCode::CONFLICT,
            Self::NotFound(_)
            | Self::TemporaryLockNotFound(_)
            | Self::TimeSlotNotFound(_)
            | Self::RoomNotFound(_)
            | Self::Expired(_) => StatusCode::NOT_FOUND,
            Self::InvalidLock => StatusCode::BAD_REQUEST,
            Self::Database(e) => e.status_code(),
            Self::Settings(e) => e.status_code(),
            Self::WeeklyLimitExceeded | Self::DailyLimitExceeded | Self::DateTooFarInFuture => {
                StatusCode::CONFLICT
            }
            Self::Unauthorized(_, _) => StatusCode::FORBIDDEN,
        }
    }
}

/// Settings service error.
#[derive(Debug, thiserror::Error)]
pub enum SettingsServiceError {
    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),
}

impl ApiError for SettingsServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::Database(e) => e.status_code(),
        }
    }
}

/// Time slot service error.
#[derive(Debug, thiserror::Error)]
pub enum TimeSlotServiceError {
    /// Time slot not found error.
    #[error("Time slot not found: {0}")]
    TimeSlotNotFound(domain::TimeId),

    /// Database error.
    #[error(transparent)]
    Database(#[from] RepositoryError),
}

impl ApiError for TimeSlotServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::TimeSlotNotFound(_) => StatusCode::NOT_FOUND,
            Self::Database(e) => e.status_code(),
        }
    }
}
