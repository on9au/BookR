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
    pub recurrence: BlockoutRecurrence,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{BookingDate, BookingDetailsAdminBlockout, RoomId, TimeId};
    use chrono::{NaiveDate, Weekday};

    /// Helper function to create a dummy blockout reason
    fn dummy_blockout(reason: &str) -> BookingDetailsAdminBlockout {
        BookingDetailsAdminBlockout {
            reason: reason.to_string(),
        }
    }

    /// Helper function to create a `BookingDate` from a string
    fn date(s: &str) -> BookingDate {
        BookingDate::from(NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap())
    }

    #[test]
    fn no_recurrence_returns_single_date() {
        let cmd = BlockoutSeriesCommand {
            room_id: RoomId::from(1),
            time_id: TimeId::from(1),
            recurrence: BlockoutRecurrence::None,
            date: date("2025-07-21"),
            reason: dummy_blockout("PD"),
        };

        let result = cmd.to_dates();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], date("2025-07-21"));
    }

    #[test]
    fn daily_recurrence_every_day() {
        let cmd = BlockoutSeriesCommand {
            room_id: RoomId::from(1),
            time_id: TimeId::from(1),
            recurrence: BlockoutRecurrence::Daily {
                end_date: date("2025-07-25"),
                interval: 1,
            },
            date: date("2025-07-21"),
            reason: dummy_blockout("Daily testing"),
        };

        let result = cmd.to_dates();
        let expected: Vec<BookingDate> = (0..5)
            .map(|i| date(&format!("2025-07-{}", 21 + i)))
            .collect();
        assert_eq!(result, expected);
    }

    #[test]
    fn daily_recurrence_every_two_days() {
        let cmd = BlockoutSeriesCommand {
            room_id: RoomId::from(1),
            time_id: TimeId::from(1),
            recurrence: BlockoutRecurrence::Daily {
                end_date: date("2025-07-29"),
                interval: 2,
            },
            date: date("2025-07-21"),
            reason: dummy_blockout("Every 2 days"),
        };

        let result = cmd.to_dates();
        let expected = vec![
            date("2025-07-21"),
            date("2025-07-23"),
            date("2025-07-25"),
            date("2025-07-27"),
            date("2025-07-29"),
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn weekly_recurrence_mondays_only() {
        let cmd = BlockoutSeriesCommand {
            room_id: RoomId::from(1),
            time_id: TimeId::from(1),
            recurrence: BlockoutRecurrence::Weekly {
                end_date: date("2025-08-11"),
                interval: 1,
                weekdays: vec![Weekday::Mon],
            },
            date: date("2025-07-21"), // a Monday
            reason: dummy_blockout("Weekly PD"),
        };

        let result = cmd.to_dates();
        let expected = vec![
            date("2025-07-21"),
            date("2025-07-28"),
            date("2025-08-04"),
            date("2025-08-11"),
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn weekly_recurrence_multiple_weekdays_every_two_weeks() {
        let cmd = BlockoutSeriesCommand {
            room_id: RoomId::from(1),
            time_id: TimeId::from(1),
            recurrence: BlockoutRecurrence::Weekly {
                end_date: date("2025-08-11"),
                interval: 2,
                weekdays: vec![Weekday::Mon, Weekday::Wed],
            },
            date: date("2025-07-21"),
            reason: dummy_blockout("Complex"),
        };

        let result = cmd.to_dates();
        let expected = vec![
            date("2025-07-21"), // Mon
            date("2025-07-23"), // Wed
            date("2025-08-04"), // Mon (skip week 1)
            date("2025-08-06"), // Wed
        ];
        assert_eq!(result, expected);
    }
}
