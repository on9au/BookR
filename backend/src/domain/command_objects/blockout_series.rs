//! Blockout Series Command Object

use std::collections::HashSet;

use chrono::{Datelike, NaiveDate, Weekday};

use crate::domain;

/// Blockout Series Command Object
#[derive(Debug)]
pub struct BlockoutSeriesCommand {
    /// Room ID for which the blockout series is created
    pub room_id: domain::RoomId,
    /// Time ID for the time slot of the blockout series
    pub time_id: domain::TimeId,
    /// Recurrence pattern for the blockout series
    pub recurrence: BlockoutRecurrence, // this enum is domain-safe
    /// Date of the blockout
    pub date: domain::BookingDate,
    /// Reason for the blockout
    pub reason: domain::BookingDetailsAdminBlockout,
}

/// Admin Booking Blockout Recurrence Enum
#[derive(Debug)]
pub enum BlockoutRecurrence {
    /// No recurrence, single blockout
    None,
    /// Daily recurrence
    Daily {
        /// Last date of the blockout series (inclusive)
        end_date: domain::BookingDate,
        /// Interval in days for the daily recurrence
        interval: u32,
    },
    /// Weekly recurrence
    Weekly {
        /// Last date of the blockout series (inclusive)
        end_date: domain::BookingDate,
        /// Interval in weeks for the weekly recurrence
        interval: u32,
        /// Weekdays on which the blockout occurs
        weekdays: Vec<Weekday>,
    },
}

impl BlockoutSeriesCommand {
    /// Convert to a list of dates based on the recurrence pattern.
    ///
    /// # Returns
    /// A vec of `domain::BookingDate` representing the dates of the blockout series.
    pub fn to_dates(&self) -> Vec<domain::BookingDate> {
        match &self.recurrence {
            // No recurrence, single blockout.
            BlockoutRecurrence::None => vec![self.date],
            // Daily recurrence. Return each date depending on the interval and end date.
            BlockoutRecurrence::Daily { end_date, interval } => {
                let mut dates: Vec<NaiveDate> = vec![];
                let mut current: NaiveDate = self.date.into();

                while current <= (*end_date).into() {
                    dates.push(current);
                    // Increment by the interval in days.
                    current += chrono::Duration::days(i64::from(*interval));
                }
                dates.into_iter().map(Into::into).collect()
            }
            // Weekly recurrence. Return each date depending on the interval, end date, and weekdays.
            BlockoutRecurrence::Weekly {
                end_date,
                interval,
                weekdays,
            } => {
                let mut dates: Vec<NaiveDate> = vec![];
                let mut current: NaiveDate = self.date.into();

                let target_weekdays: HashSet<chrono::Weekday> = weekdays.iter().copied().collect();

                // Iterate through each week starting from the current date.
                while current <= (*end_date).into() {
                    // Iterate for each day of the week (0 to 6).
                    for i in 0..7 {
                        let candidate = current + chrono::Duration::days(i);
                        // Return early if we exceed the end date.
                        if candidate > (*end_date).into() {
                            break;
                        }
                        // If the candidate date's weekday is in the target weekdays, add it to the list.
                        if target_weekdays.contains(&candidate.weekday()) {
                            dates.push(candidate);
                        }
                    }
                    // Increment the current date by the interval in weeks.
                    current += chrono::Duration::weeks(i64::from(*interval));
                }

                dates.into_iter().map(Into::into).collect()
            }
        }
    }
}
