//! Temporary lock entity definition.

use chrono::{DateTime, NaiveDate, Utc};

use crate::domain::{BookingDate, ExpiresAt, LockId, RoomId, TimeId, UserId};

/// Represents a temporary lock in the system.
#[derive(Debug)]
pub struct TemporaryLock {
    /// Unique identifier for the temporary lock
    pub id: LockId,
    /// The user ID associated with the temporary lock
    pub user_id: UserId,
    /// The room ID associated with the temporary lock
    pub room_id: RoomId,
    /// The time slot ID associated with the temporary lock
    pub time_id: TimeId,
    /// The date of the temporary lock
    pub date: BookingDate,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Expiration timestamp for the temporary lock
    pub expires_at: ExpiresAt,
}

/// Create temporary lock struct for creating a new time slot.
#[derive(Debug)]
pub struct CreateTemporaryLock {
    /// Unique identifier for the temporary lock
    pub id: Option<LockId>,
    /// The user ID associated with the temporary lock
    pub user_id: UserId,
    /// The room ID associated with the temporary lock
    pub room_id: RoomId,
    /// The time slot ID associated with the temporary lock
    pub time_id: TimeId,
    /// The date of the temporary lock
    pub date: NaiveDate,
    /// Expiration timestamp for the temporary lock
    pub expires_at: ExpiresAt,
}

impl TemporaryLock {
    /// Did the temporary lock expire?
    ///
    /// # Returns
    /// `true` if the lock has expired, `false` otherwise.
    #[must_use]
    pub fn has_expired(&self) -> bool {
        self.expires_at.is_expired()
    }
}
