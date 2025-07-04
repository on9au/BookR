//! System Settings model struct definition

use chrono::{DateTime, Utc};

/// System Settings model struct
#[derive(Debug, sqlx::FromRow)]
pub struct SystemSettings {
    /// ID of the system settings
    pub id: i64,
    /// Maximum number of bookings allowed per week
    pub max_bookings_per_week: Option<i64>,
    /// Maximum number of bookings allowed per day
    pub max_bookings_per_day: Option<i64>,
    /// Maximum number of days in advance a booking can be made
    pub max_days_in_advance: Option<i64>,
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
