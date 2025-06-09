//! Enum conversions.

use crate::{domain, infrastructure::models};

impl From<models::BookingStatus> for domain::BookingStatus {
    fn from(status: models::BookingStatus) -> Self {
        match status {
            models::BookingStatus::Pending => Self::Pending,
            models::BookingStatus::Approved => Self::Approved,
            models::BookingStatus::Rejected => Self::Rejected,
            models::BookingStatus::Cancelled => Self::Cancelled,
            models::BookingStatus::AdminBlockout => Self::AdminBlockout,
        }
    }
}

impl From<domain::BookingStatus> for models::BookingStatus {
    fn from(status: domain::BookingStatus) -> Self {
        match status {
            domain::BookingStatus::Pending => Self::Pending,
            domain::BookingStatus::Approved => Self::Approved,
            domain::BookingStatus::Rejected => Self::Rejected,
            domain::BookingStatus::Cancelled => Self::Cancelled,
            domain::BookingStatus::AdminBlockout => Self::AdminBlockout,
        }
    }
}
