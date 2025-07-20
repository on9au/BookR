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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TimeId;
    use crate::error::TimeSlotError;
    use chrono::{NaiveTime, Utc};

    /// Helper function to create a sample `TimeSlot` instance
    fn sample_time_slot() -> TimeSlot {
        TimeSlot {
            id: TimeId::from(1),
            name: "Idk recess".to_string(),
            start_time: NaiveTime::from_hms_opt(10, 0, 0).unwrap(),
            end_time: NaiveTime::from_hms_opt(11, 0, 0).unwrap(),
            student_bookable: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn valid_update_time_range_succeeds() {
        let mut ts = sample_time_slot();
        let start = NaiveTime::from_hms_opt(12, 0, 0).unwrap();
        let end = NaiveTime::from_hms_opt(13, 0, 0).unwrap();

        assert!(ts.update_time_range(start, end).is_ok());
        assert_eq!(ts.start_time(), start);
        assert_eq!(ts.end_time(), end);
    }

    #[test]
    fn invalid_update_time_range_fails() {
        let mut ts = sample_time_slot();
        let start = NaiveTime::from_hms_opt(14, 0, 0).unwrap();
        let end = NaiveTime::from_hms_opt(13, 0, 0).unwrap();

        let result = ts.update_time_range(start, end);
        assert!(matches!(result, Err(TimeSlotError::InvalidTimeSlot)));
    }

    #[test]
    fn time_range_returns_correct_tuple() {
        let ts = sample_time_slot();
        assert_eq!(ts.time_range(), (ts.start_time, ts.end_time));
    }

    #[test]
    fn create_time_slot_with_valid_range_succeeds() {
        let start = NaiveTime::from_hms_opt(9, 0, 0).unwrap();
        let end = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let result = CreateTimeSlot::new(Some(TimeId::from(2)), "Morning".into(), start, end, true);
        assert!(result.is_ok());
    }

    #[test]
    fn create_time_slot_with_invalid_range_fails() {
        let start = NaiveTime::from_hms_opt(11, 0, 0).unwrap();
        let end = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let result = CreateTimeSlot::new(None, "Oops".into(), start, end, true);
        assert!(matches!(result, Err(TimeSlotError::InvalidTimeSlot)));
    }
}
