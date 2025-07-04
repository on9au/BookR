//! Settings conversions.

use crate::{domain, infrastructure::models};

impl From<models::SystemSettings> for domain::SystemSettings {
    fn from(settings: models::SystemSettings) -> Self {
        Self {
            max_bookings_per_week: settings.max_bookings_per_week,
            max_bookings_per_day: settings.max_bookings_per_day,
            temporary_lock_minutes: settings.temporary_lock_minutes,
            max_days_in_advance: settings.max_days_in_advance,
            require_admin_approval: settings.require_admin_approval,
            created_at: settings.created_at,
            updated_at: settings.updated_at,
        }
    }
}

impl From<domain::SystemSettings> for models::SystemSettings {
    fn from(settings: domain::SystemSettings) -> Self {
        Self {
            id: 1, // singleton
            max_bookings_per_week: settings.max_bookings_per_week,
            max_bookings_per_day: settings.max_bookings_per_day,
            temporary_lock_minutes: settings.temporary_lock_minutes,
            max_days_in_advance: settings.max_days_in_advance,
            require_admin_approval: settings.require_admin_approval,
            created_at: settings.created_at,
            updated_at: settings.updated_at,
        }
    }
}

impl From<domain::ModifySettingsCommand> for models::SystemSettings {
    fn from(command: domain::ModifySettingsCommand) -> Self {
        Self {
            id: 1, // singleton
            max_bookings_per_week: command.max_bookings_per_week,
            max_bookings_per_day: command.max_bookings_per_day,
            temporary_lock_minutes: command.temporary_lock_minutes,
            max_days_in_advance: command.max_days_in_advance,
            require_admin_approval: command.require_admin_approval,
            created_at: chrono::Utc::now(), // does not matter for updates
            updated_at: chrono::Utc::now(), // does not matter for updates
        }
    }
}
