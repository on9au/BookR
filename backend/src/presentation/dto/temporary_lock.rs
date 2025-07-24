//! Temporary lock DTOs.

use chrono::{DateTime, NaiveDate, Utc};

/// Temporary lock DTO.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TemporaryLock {
    /// Unique identifier for the temporary lock
    pub id: i64,
    /// The room associated with the temporary lock
    pub room: super::RoomStudent,
    /// The time slot associated with the temporary lock
    pub time_slot: super::TimeSlotStudent,
    /// The date of the temporary lock
    pub date: NaiveDate,
    /// Expiration timestamp for the temporary lock
    pub expires_at: DateTime<Utc>,
}

/// Create temporary lock DTO for creating a new temporary lock.
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateTemporaryLock {
    /// The room ID associated with the temporary lock
    pub room_id: i64,
    /// The time slot ID associated with the temporary lock
    pub time_id: i64,
    /// The date of the temporary lock
    pub date: NaiveDate,
}
