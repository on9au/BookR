//! Modify Settings Command Object

/// Modify Settings Command Object
#[derive(Debug, PartialEq, Eq)]
pub struct ModifySettingsCommand {
    /// Maximum number of bookings allowed per week
    pub max_bookings_per_week: i64,
    /// Maximum number of bookings allowed per day
    pub max_bookings_per_day: Option<i64>,
    /// Temporary lock duration in minutes
    pub temporary_lock_minutes: i64,
    /// Whether admin approval is required for bookings
    pub require_admin_approval: bool,
}
