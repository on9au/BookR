//! Enum conversions.

use crate::{domain, infrastructure::models};

// BookingStatus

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

// UserRole

impl From<models::UserRole> for domain::UserRole {
    fn from(role: models::UserRole) -> Self {
        match role {
            models::UserRole::Student => Self::Student,
            models::UserRole::Admin => Self::Admin,
        }
    }
}

impl From<domain::UserRole> for models::UserRole {
    fn from(role: domain::UserRole) -> Self {
        match role {
            domain::UserRole::Student => Self::Student,
            domain::UserRole::Admin => Self::Admin,
        }
    }
}

impl From<domain::SortDir> for models::SortDir {
    fn from(dir: domain::SortDir) -> Self {
        match dir {
            domain::SortDir::Asc => Self::Asc,
            domain::SortDir::Desc => Self::Desc,
        }
    }
}
