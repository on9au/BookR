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
            created_at: Some(model.created_at),
            updated_at: Some(model.updated_at),
        }
    }
}

// TODO: implement From<domain::Booking> for models::CreateBooking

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
