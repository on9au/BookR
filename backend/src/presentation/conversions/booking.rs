//! Booking conversions.

use crate::{domain, presentation::dto};

impl
    From<(
        domain::Booking,
        Option<&domain::Room>,
        Option<&domain::TimeSlot>,
    )> for dto::BookingStudent
{
    fn from(
        (booking, room, time): (
            domain::Booking,
            Option<&domain::Room>,
            Option<&domain::TimeSlot>,
        ),
    ) -> Self {
        Self {
            id: booking.id.into(),
            room_name: room.map(|x| x.name.to_string()),
            date: booking.date.into(),
            time_slot_name: time.map(|x| x.name.to_string()),
            status: booking.status.into(),
        }
    }
}

impl
    From<(
        domain::Booking,
        Option<domain::Room>,
        Option<domain::TimeSlot>,
    )> for dto::BookingDetailedStudent
{
    fn from(
        (booking, room, time): (
            domain::Booking,
            Option<domain::Room>,
            Option<domain::TimeSlot>,
        ),
    ) -> Self {
        Self {
            id: booking.id.into(),
            room: room.map(Into::into),
            date: booking.date.into(),
            time: time.map(Into::into),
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
