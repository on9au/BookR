//! Settings entity definition

use chrono::{DateTime, Utc};

/// System settings entity
#[derive(Debug, PartialEq, Eq)]
pub struct SystemSettings {
    /// Maximum number of bookings allowed per week
    pub max_bookings_per_week: Option<i64>,
    /// Maximum number of bookings allowed per day
    pub max_bookings_per_day: Option<i64>,
    /// Temporary lock duration in minutes
    pub temporary_lock_minutes: i64,
    /// Maximum number of days in advance a booking can be made
    pub max_days_in_advance: Option<i64>,
    /// Whether admin approval is required for bookings
    /// or to directly book a slot
    pub require_admin_approval: bool,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

impl SystemSettings {
    /// Convert the temporary lock duration to `chrono::Duration`
    ///
    /// # Returns
    /// A `chrono::Duration` representing the temporary lock duration
    #[must_use]
    pub const fn temporary_lock_duration(&self) -> chrono::Duration {
        chrono::Duration::minutes(self.temporary_lock_minutes)
    }

    /// Is the date too far in the future for booking?
    ///
    /// # Arguments
    /// - `date` - The date to check
    ///
    /// # Returns
    /// `true` if the date is too far in the future, `false` otherwise
    #[must_use]
    pub fn is_date_too_far_in_future(&self, date: chrono::NaiveDate) -> bool {
        self.max_days_in_advance.map_or_else(
            || false,
            |max_days| {
                if max_days <= 0 {
                    return false; // No limit on future dates
                }
                let today = chrono::Utc::now().date_naive();
                let max_date = today + chrono::Duration::days(max_days);
                date > max_date
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to create a sample `SystemSettings` instance
    fn sample_settings() -> SystemSettings {
        SystemSettings {
            max_bookings_per_week: Some(10),
            max_bookings_per_day: Some(2),
            temporary_lock_minutes: 30,   // 30 minutes lock duration
            max_days_in_advance: Some(7), // Max 7 days in advance
            require_admin_approval: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_temporary_lock_duration() {
        let settings = sample_settings();

        assert_eq!(
            settings.temporary_lock_duration(),
            chrono::Duration::minutes(30)
        );
    }

    #[test]
    fn test_is_date_too_far_in_future() {
        let settings = sample_settings();

        let today = Utc::now().date_naive();
        assert!(!settings.is_date_too_far_in_future(today));

        let future_date = today + chrono::Duration::days(8); // Greater than max_days_in_advance
        assert!(settings.is_date_too_far_in_future(future_date));
    }
}
