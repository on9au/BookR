//! Booking conversions.

use sqlx::types::Json;

use crate::{domain, infrastructure::models};

// Booking

impl From<models::Booking> for domain::Booking {
    fn from(model: models::Booking) -> Self {
        Self {
            id: model.booking_id.into(),
            user_id: model.user_id.into(),
            room_id: model.room_id.into(),
            date: model.date.into(),
            time_id: model.time_id.into(),
            status: model.status.into(),
            details: model.details.into(),
            created_at: Some(model.created_at),
            updated_at: Some(model.updated_at),
        }
    }
}

impl From<domain::Booking> for models::CreateBooking {
    fn from(booking: domain::Booking) -> Self {
        Self {
            user_id: booking.user_id.into(),
            room_id: booking.room_id.into(),
            date: booking.date.value(),
            time_id: booking.time_id.into(),
            status: booking.status.into(),
            details: booking.details.into(),
        }
    }
}

// TODO: implement From<domain::Booking> for models::UpdateBooking
// CONTEXT:
// Domain (entity) should be able to convert to UpdateBooking model for partial updates.
// Since it's a partial update, we need to check which fields on the entity have been changed.
// Therefore, we need to implement dirty tracking.
// Maybe create a proc macro to derive dirty tracking for entities?

// BookingDetails

impl From<Json<models::BookingDetails>> for domain::BookingDetails {
    fn from(Json(model): Json<models::BookingDetails>) -> Self {
        match model {
            models::BookingDetails::Student {
                purpose,
                attendees,
                requirements,
            } => Self::Student {
                purpose,
                attendees,
                requirements,
            },
            models::BookingDetails::AdminBlockout { reason } => Self::AdminBlockout { reason },
        }
    }
}

impl From<domain::BookingDetails> for Json<models::BookingDetails> {
    fn from(details: domain::BookingDetails) -> Self {
        match details {
            domain::BookingDetails::Student {
                purpose,
                attendees,
                requirements,
            } => Self::from(models::BookingDetails::Student {
                purpose,
                attendees,
                requirements,
            }),
            domain::BookingDetails::AdminBlockout { reason } => {
                Self::from(models::BookingDetails::AdminBlockout { reason })
            }
        }
    }
}
