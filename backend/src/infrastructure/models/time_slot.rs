//! Time slot models for the database.
//!
//! Contains the time slot struct, and related structs to interact with the database.

use chrono::{DateTime, NaiveTime, Utc};
use sqlx::FromRow;

/// Represents a time slot in the system.
#[derive(Debug, FromRow)]
pub struct TimeSlot {
    /// Unique identifier for the time slot as an integer
    pub(in crate::infrastructure) id: i64,
    /// The name of the time slot
    pub(in crate::infrastructure) name: String,
    /// The start time of the time slot
    pub(in crate::infrastructure) start_time: NaiveTime,
    /// The end time of the time slot
    pub(in crate::infrastructure) end_time: NaiveTime,
    /// Whether students can book this time slot
    pub(in crate::infrastructure) student_bookable: bool,
    /// Created at timestamp
    pub(in crate::infrastructure) created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub(in crate::infrastructure) updated_at: DateTime<Utc>,
    #[allow(dead_code)]
    /// Deleted at timestamp, if the time slot is deleted
    pub(in crate::infrastructure) deleted_at: Option<DateTime<Utc>>,
}

/// Create time slot struct for creating a new time slot.
#[derive(Debug)]
pub struct CreateTimeSlot {
    /// Unique identifier for the time slot as an integer
    pub(in crate::infrastructure) id: Option<i64>,
    /// The name of the time slot
    pub(in crate::infrastructure) name: String,
    /// The start time of the time slot
    pub(in crate::infrastructure) start_time: NaiveTime,
    /// The end time of the time slot
    pub(in crate::infrastructure) end_time: NaiveTime,
    /// Whether students can book this time slot
    pub(in crate::infrastructure) student_bookable: bool,
}
