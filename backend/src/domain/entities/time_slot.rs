//! Time slot entity definition.

use chrono::{DateTime, NaiveTime, Utc};

use crate::domain::TimeId;

/// Represents a time slot in the system.
#[derive(Debug)]
pub struct TimeSlot {
    /// Unique identifier for the time slot as an integer
    pub id: TimeId,
    /// The name of the time slot
    pub name: String,
    /// The start time of the time slot
    pub start_time: NaiveTime,
    /// The end time of the time slot
    pub end_time: NaiveTime,
    /// Whether students can book this time slot
    pub student_bookable: bool,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Create time slot struct for creating a new time slot.
#[derive(Debug)]
pub struct CreateTimeSlot {
    /// Unique identifier for the time slot as an integer
    pub id: Option<TimeId>,
    /// The name of the time slot
    pub name: String,
    /// The start time of the time slot
    pub start_time: NaiveTime,
    /// The end time of the time slot
    pub end_time: NaiveTime,
    /// Whether students can book this time slot
    pub student_bookable: bool,
}
