//! Booking conversions.

use crate::{domain, presentation::dto};

impl From<(domain::Booking, &domain::Room, &domain::TimeSlot)> for dto::BookingStudent {
    fn from((booking, room, time): (domain::Booking, &domain::Room, &domain::TimeSlot)) -> Self {
        Self {
            id: booking.id.into(),
            room_name: room.name.to_string(),
            date: booking.date.into(),
            time_slot_name: time.name.to_string(),
            status: booking.status.into(),
        }
    }
}

impl From<(domain::Booking, domain::Room, domain::TimeSlot)> for dto::BookingDetailedStudent {
    fn from((booking, room, time): (domain::Booking, domain::Room, domain::TimeSlot)) -> Self {
        Self {
            id: booking.id.into(),
            room: room.into(),
            date: booking.date.into(),
            time: time.into(),
            status: booking.status.into(),
            details: booking.details.into(),
        }
    }
}

impl From<domain::BookingStatus> for dto::BookingStatus {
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

impl From<dto::BookingStatus> for domain::BookingStatus {
    fn from(status: dto::BookingStatus) -> Self {
        match status {
            dto::BookingStatus::Pending => Self::Pending,
            dto::BookingStatus::Approved => Self::Approved,
            dto::BookingStatus::Rejected => Self::Rejected,
            dto::BookingStatus::Cancelled => Self::Cancelled,
            dto::BookingStatus::AdminBlockout => Self::AdminBlockout,
        }
    }
}

impl From<domain::BookingDetailsStudent> for dto::BookingDetailsStudent {
    fn from(details: domain::BookingDetailsStudent) -> Self {
        Self {
            purpose: details.purpose,
            attendees: details.attendees,
            requirements: details.requirements,
        }
    }
}

impl From<dto::BookingDetailsStudent> for domain::BookingDetailsStudent {
    fn from(details: dto::BookingDetailsStudent) -> Self {
        Self {
            purpose: details.purpose,
            attendees: details.attendees,
            requirements: details.requirements,
        }
    }
}

impl From<domain::BookingDetailsAdminBlockout> for dto::BookingDetailsAdminBlockout {
    fn from(details: domain::BookingDetailsAdminBlockout) -> Self {
        Self {
            reason: details.reason,
        }
    }
}

impl From<dto::BookingDetailsAdminBlockout> for domain::BookingDetailsAdminBlockout {
    fn from(details: dto::BookingDetailsAdminBlockout) -> Self {
        Self {
            reason: details.reason,
        }
    }
}

impl From<domain::BookingDetails> for dto::BookingDetails {
    fn from(details: domain::BookingDetails) -> Self {
        match details {
            domain::BookingDetails::Student(student_details) => {
                Self::Student(student_details.into())
            }
            domain::BookingDetails::AdminBlockout(admin_blockout_details) => {
                Self::AdminBlockout(admin_blockout_details.into())
            }
        }
    }
}

impl From<dto::BookingSortKey> for domain::BookingSortKey {
    fn from(key: dto::BookingSortKey) -> Self {
        match key {
            dto::BookingSortKey::CreatedAt => Self::CreatedAt,
            dto::BookingSortKey::UpdatedAt => Self::UpdatedAt,
            dto::BookingSortKey::Id => Self::Id,
            dto::BookingSortKey::Date => Self::Date,
            dto::BookingSortKey::TimeId => Self::TimeId,
            dto::BookingSortKey::UserId => Self::UserId,
            dto::BookingSortKey::RoomId => Self::RoomId,
            dto::BookingSortKey::Status => Self::Status,
        }
    }
}
