//! Time slot entity definition.

use chrono::{DateTime, NaiveTime, Utc};

use crate::{domain::TimeId, error::TimeSlotError};

/// Represents a time slot in the system.
#[derive(Debug, PartialEq, Eq)]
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
    /// Update the time range of the time slot.
    ///
    /// # Arguments
    /// - `new_start` - The new start time for the time slot.
    /// - `new_end` - The new end time for the time slot.
    ///
    /// # Errors
    /// Returns an error if the new start time is not before the new end time, indicating an invalid time slot.
    pub fn update_time_range(
        &mut self,
        new_start: NaiveTime,
        new_end: NaiveTime,
    ) -> Result<(), TimeSlotError> {
        if new_start >= new_end {
            return Err(TimeSlotError::InvalidTimeSlot);
        }

        self.start_time = new_start;
        self.end_time = new_end;
        Ok(())
    }

    /// Get the time range of the time slot.
    ///
    /// # Returns
    /// A tuple containing the start and end times of the time slot.
    #[must_use]
    pub const fn time_range(&self) -> (NaiveTime, NaiveTime) {
        (self.start_time, self.end_time)
    }

    /// Get the start time of the time slot.
    ///
    /// # Returns
    /// The start time of the time slot.
    #[must_use]
    pub const fn start_time(&self) -> NaiveTime {
        self.start_time
    }

    /// Get the end time of the time slot.
    ///
    /// # Returns
    /// The end time of the time slot.
    #[must_use]
    pub const fn end_time(&self) -> NaiveTime {
        self.end_time
    }
}

impl CreateTimeSlot {
    /// Create a new time slot with the provided details.
    ///
    /// # Arguments
    /// - `id` - Unique identifier for the time slot.
    /// - `name` - The name of the time slot.
    /// - `start_time` - The start time of the time slot.
    /// - `end_time` - The end time of the time slot.
    /// - `student_bookable` - Whether students can book this time slot.
    ///
    /// # Errors
    /// Returns an error if the start time is not before the end time, indicating an invalid time slot.
    pub fn new(
        id: Option<TimeId>,
        name: String,
        start_time: NaiveTime,
        end_time: NaiveTime,
        student_bookable: bool,
    ) -> Result<Self, TimeSlotError> {
        // Validate the time slot
        if start_time >= end_time {
            return Err(TimeSlotError::InvalidTimeSlot);
        }

        Ok(Self {
            id,
            name,
            start_time,
            end_time,
            student_bookable,
        })
    }
}
