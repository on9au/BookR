//! Time slot models for the database.
//!
//! Contains the time slot struct, and related structs to interact with the database.

/// Represents a temporary lock in the system.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TemporaryLock {
    /// Unique identifier for the temporary lock
    pub(in crate::infrastructure) id: i64,
    /// The user ID associated with the temporary lock
    pub(in crate::infrastructure) user_id: String,
    /// The room ID associated with the temporary lock
    pub(in crate::infrastructure) room_id: i64,
    /// The time slot ID associated with the temporary lock
    pub(in crate::infrastructure) time_id: i64,
    /// The date of the temporary lock
    pub(in crate::infrastructure) date: chrono::NaiveDate,
    /// Created at timestamp
    pub(in crate::infrastructure) created_at: chrono::DateTime<chrono::Utc>,
    /// Expiration timestamp for the temporary lock
    pub(in crate::infrastructure) expires_at: chrono::DateTime<chrono::Utc>,
}

/// Create temporary lock struct for creating a new time slot.
#[derive(Debug)]
pub struct CreateTemporaryLock {
    /// Unique identifier for the temporary lock
    pub(in crate::infrastructure) id: Option<i64>,
    /// The user ID associated with the temporary lock
    pub(in crate::infrastructure) user_id: String,
    /// The room ID associated with the temporary lock
    pub(in crate::infrastructure) room_id: i64,
    /// The time slot ID associated with the temporary lock
    pub(in crate::infrastructure) time_id: i64,
    /// The date of the temporary lock
    pub(in crate::infrastructure) date: chrono::NaiveDate,
    /// Expiration timestamp for the temporary lock
    pub(in crate::infrastructure) expires_at: chrono::DateTime<chrono::Utc>,
}
