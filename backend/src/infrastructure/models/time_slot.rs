//! Time slot models for the database.
//!
//! Contains the time slot struct, and related structs to interact with the database.

use chrono::{DateTime, NaiveTime, Utc};
use derive_builder::Builder;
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
    /// Whether students can book this time slot
    pub student_bookable: bool,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Create time slot struct for creating a new time slot.
///
/// This struct should be constructed via the [`CreateTimeSlotBuilder`] only.
/// All fields are required
#[derive(Debug, Builder)]
#[builder(setter(into))]
pub struct CreateTimeSlot {
    /// The name of the time slot
    pub(in crate::infrastructure) name: String,
    /// The start time of the time slot
    pub(in crate::infrastructure) start_time: NaiveTime,
    /// The end time of the time slot
    pub(in crate::infrastructure) end_time: NaiveTime,
    /// Whether students can book this time slot
    pub(in crate::infrastructure) student_bookable: bool,
}

/// Update time slot struct for updating an existing time slot.
///
/// This struct should be constructed via the [`UpdateTimeSlotBuilder`] only.
/// All fields are optional to support partial updates
#[derive(Debug, Default, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct UpdateTimeSlot {
    /// The name of the time slot
    pub(in crate::infrastructure) name: Option<String>,
    /// The start time of the time slot
    pub(in crate::infrastructure) start_time: Option<NaiveTime>,
    /// The end time of the time slot
    pub(in crate::infrastructure) end_time: Option<NaiveTime>,
    /// Whether students can book this time slot
    pub(in crate::infrastructure) student_bookable: Option<bool>,
}
