//! Booking conversions.

use sqlx::types::Json;

use crate::{domain, infrastructure::models};

// Booking

impl From<models::Booking> for domain::Booking {
    fn from(model: models::Booking) -> Self {
        Self {
            id: model.id.into(),
            user_id: model.user_id.into(),
            room_id: model.room_id.into(),
            date: model.date.into(),
            time_id: model.time_id.into(),
            status: model.status.into(),
            details: model.details.into(),
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

impl From<domain::Booking> for models::Booking {
    fn from(booking: domain::Booking) -> Self {
        Self {
            id: booking.id.into(),
            user_id: booking.user_id.into(),
            room_id: booking.room_id.into(),
            date: booking.date.into(),
            time_id: booking.time_id.into(),
            status: booking.status.into(),
            details: booking.details.into(),
            created_at: booking.created_at,
            updated_at: booking.updated_at,
        }
    }
}

impl From<domain::CreateBooking> for models::CreateBooking {
    fn from(create: domain::CreateBooking) -> Self {
        Self {
            id: create.id.map(Into::into),
            user_id: create.user_id.into(),
            room_id: create.room_id.into(),
            date: create.date.into(),
            time_id: create.time_id.into(),
            status: create.status.into(),
            details: create.details.into(),
        }
    }
}

// BookingDetails

impl From<Json<models::BookingDetails>> for domain::BookingDetails {
    fn from(Json(model): Json<models::BookingDetails>) -> Self {
        match model {
            models::BookingDetails::Student {
                purpose,
                attendees,
                requirements,
            } => Self::Student(domain::BookingDetailsStudent {
                purpose,
                attendees,
                requirements,
            }),
            models::BookingDetails::AdminBlockout { reason } => {
                Self::AdminBlockout(domain::BookingDetailsAdminBlockout { reason })
            }
        }
    }
}

impl From<domain::BookingDetails> for Json<models::BookingDetails> {
    fn from(details: domain::BookingDetails) -> Self {
        match details {
            domain::BookingDetails::Student(inner) => inner.into(),
            domain::BookingDetails::AdminBlockout(inner) => inner.into(),
        }
    }
}

impl From<domain::BookingDetailsStudent> for Json<models::BookingDetails> {
    fn from(details: domain::BookingDetailsStudent) -> Self {
        Self(models::BookingDetails::Student {
            purpose: details.purpose,
            attendees: details.attendees,
            requirements: details.requirements,
        })
    }
}

impl From<domain::BookingDetailsAdminBlockout> for Json<models::BookingDetails> {
    fn from(details: domain::BookingDetailsAdminBlockout) -> Self {
        Self(models::BookingDetails::AdminBlockout {
            reason: details.reason,
        })
    }
}
