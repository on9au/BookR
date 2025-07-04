//! Admin Settings conversions.

use crate::{domain, presentation::dto};

impl From<dto::AdminSettings> for domain::ModifySettingsCommand {
    fn from(dto: dto::AdminSettings) -> Self {
        Self {
            max_bookings_per_week: dto.max_bookings_per_week,
            max_bookings_per_day: dto.max_bookings_per_day,
            temporary_lock_minutes: dto.temporary_lock_minutes,
            max_days_in_advance: dto.max_days_in_advance,
            require_admin_approval: dto.require_admin_approval,
        }
    }
}

impl From<domain::SystemSettings> for dto::AdminSettings {
    fn from(settings: domain::SystemSettings) -> Self {
        Self {
            max_bookings_per_week: settings.max_bookings_per_week,
            max_bookings_per_day: settings.max_bookings_per_day,
            temporary_lock_minutes: settings.temporary_lock_minutes,
            max_days_in_advance: settings.max_days_in_advance,
            require_admin_approval: settings.require_admin_approval,
        }
    }
}
