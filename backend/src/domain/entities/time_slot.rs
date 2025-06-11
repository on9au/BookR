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

impl TimeSlot {
    /// Check if the time slot is bookable by students.
    ///
    /// # Returns
    /// `true` if the time slot is bookable by students, `false` otherwise.
    #[must_use]
    pub const fn is_student_bookable(&self) -> bool {
        self.student_bookable
    }

    /// Check if the time slot is valid.
    ///
    /// # Returns
    /// `true` if the time slot is valid, `false` otherwise.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.start_time < self.end_time
    }

    /// Rename the time slot.
    ///
    /// # Arguments
    /// - `new_name` - The new name for the time slot.
    pub fn rename(&mut self, new_name: impl Into<String>) {
        self.name = new_name.into();
    }

    /// Change the start time of the time slot.
    ///
    /// # Arguments
    /// - `new_start_time` - The new start time for the time slot.
    pub const fn change_start_time(&mut self, new_start_time: NaiveTime) {
        self.start_time = new_start_time;
    }

    /// Change the end time of the time slot.
    ///
    /// # Arguments
    /// - `new_end_time` - The new end time for the time slot.
    pub const fn change_end_time(&mut self, new_end_time: NaiveTime) {
        self.end_time = new_end_time;
    }

    /// Set whether the time slot is bookable by students.
    ///
    /// # Arguments
    /// - `bookable` - Whether the time slot should be bookable by students.
    pub const fn set_student_bookable(&mut self, bookable: bool) {
        self.student_bookable = bookable;
    }
}
