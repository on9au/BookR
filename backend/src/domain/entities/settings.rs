//! Settings entity definition

use chrono::{DateTime, Utc};

/// System settings entity
#[derive(Debug, PartialEq, Eq)]
pub struct SystemSettings {
    /// Maximum number of bookings allowed per week
    pub max_bookings_per_week: i64,
    /// Maximum number of bookings allowed per day
    pub max_bookings_per_day: Option<i64>,
    /// Temporary lock duration in minutes
    pub temporary_lock_minutes: i64,
    /// Whether admin approval is required for bookings
    /// or to directly book a slot
    pub require_admin_approval: bool,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

impl SystemSettings {
    /// Can the user book a slot?
    ///
    /// # Arguments
    /// - `current_week_count` - The current number of bookings in the week the user has made
    /// - `current_day_count` - The current number of bookings in the day the user has made
    ///
    /// # Returns
    /// `true` if the user can book a slot, `false` otherwise
    #[must_use]
    pub const fn can_student_book(&self, current_week_count: i64, current_day_count: i64) -> bool {
        if let Some(day_limit) = self.max_bookings_per_day {
            if current_day_count >= day_limit {
                return false;
            }
        }
        current_week_count < self.max_bookings_per_week
    }

    /// Convert the temporary lock duration to `chrono::Duration`
    ///
    /// # Returns
    /// A `chrono::Duration` representing the temporary lock duration
    #[must_use]
    pub const fn temporary_lock_duration(&self) -> chrono::Duration {
        chrono::Duration::minutes(self.temporary_lock_minutes)
    }
}
