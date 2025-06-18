//! Availability conversions.

use crate::{domain, presentation::dto};

impl From<domain::AvailabilityStatus> for dto::AvailabilityStatus {
    fn from(status: domain::AvailabilityStatus) -> Self {
        match status {
            domain::AvailabilityStatus::Available => Self::Available,
            domain::AvailabilityStatus::Unavailable => Self::Unavailable,
        }
    }
}
