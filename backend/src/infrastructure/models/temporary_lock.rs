//! Time slot models for the database.
//!
//! Contains the time slot struct, and related structs to interact with the database.

use derive_builder::Builder;

/// Represents a temporary lock in the system.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TemporaryLock {
    /// Unique identifier for the temporary lock
    pub lock_id: i64,
    /// The user ID associated with the temporary lock
    pub user_id: String,
    /// The room ID associated with the temporary lock
    pub room_id: i64,
    /// The time slot ID associated with the temporary lock
    pub time_id: i64,
    /// The date of the temporary lock
    pub date: chrono::NaiveDate,
    /// Created at timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Expiration timestamp for the temporary lock
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// Create temporary lock struct for creating a new time slot.
///
/// This struct should be constructed via the [`CreateTemporaryLockBuilder`] only.
/// All fields are required
#[derive(Debug, Builder)]
#[builder(setter(into))]
pub struct CreateTemporaryLock {
    /// The user ID associated with the temporary lock
    pub(in crate::infrastructure) user_id: String,
    /// The room ID associated with the temporary lock
    pub(in crate::infrastructure) room_id: i64,
    /// The time slot ID associated with the temporary lock
    pub(in crate::infrastructure) time_id: i64,
    /// The date of the temporary lock
    pub(in crate::infrastructure) date: chrono::NaiveDate,
}

/// Update temporary lock struct for updating an existing time slot.
///
/// This struct should be constructed via the [`UpdateTemporaryLockBuilder`] only.
#[derive(Debug, Default, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct UpdateTemporaryLock {
    /// The user ID associated with the temporary lock
    pub(in crate::infrastructure) user_id: Option<String>,
    /// The room ID associated with the temporary lock
    pub(in crate::infrastructure) room_id: Option<i64>,
    /// The time slot ID associated with the temporary lock
    pub(in crate::infrastructure) time_id: Option<i64>,
    /// The date of the temporary lock
    pub(in crate::infrastructure) date: Option<chrono::NaiveDate>,
}
