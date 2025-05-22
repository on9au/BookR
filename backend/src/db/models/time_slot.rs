//! Time slot models for the database.
//!
//! Contains the time slot struct, and related structs to interact with the database.

use chrono::{DateTime, NaiveTime, Utc};
use sqlx::FromRow;

/// Represents a time slot in the system.
#[derive(Debug, FromRow)]
pub struct TimeSlot {
    /// Unique identifier for the time slot as an integer
    pub time_id: i64,
    /// The name of the time slot
    pub name: String,
    /// The start time of the time slot
    pub start_time: NaiveTime,
    /// The end time of the time slot
    pub end_time: NaiveTime,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Create time slot struct for creating a new time slot.
#[derive(Debug)]
pub struct CreateTimeSlot {
    /// The name of the time slot
    pub name: String,
    /// The start time of the time slot
    pub start_time: NaiveTime,
    /// The end time of the time slot
    pub end_time: NaiveTime,
}

/// Update time slot struct for updating an existing time slot.
#[derive(Debug)]
pub struct UpdateTimeSlot {
    /// The name of the time slot
    pub name: Option<String>,
    /// The start time of the time slot
    pub start_time: Option<NaiveTime>,
    /// The end time of the time slot
    pub end_time: Option<NaiveTime>,
}
