//! Booking models for the database.
//!
//! Contains the booking struct, and related structs to interact with the database.

use chrono::{DateTime, NaiveDate, Utc};
use derive_builder::Builder;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::enums;

/// Represents a booking in the system.
#[derive(Debug, FromRow)]
pub struct Booking {
    /// Unique identifier for the booking as an integer
    pub booking_id: i64,
    /// The ID of the user who made the booking
    pub user_id: String,
    /// The ID of the room being booked
    pub room_id: i64,
    /// The date of the booking
    pub date: NaiveDate,
    /// The ID of the time slot being booked
    pub time_id: i64,
    /// The status of the booking
    pub status: enums::BookingStatus,
    /// The details of the booking
    pub details: sqlx::types::Json<BookingDetails>,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Create booking struct for creating a new booking.
///
/// This struct should be constructed via the [`CreateBookingBuilder`] only.
/// All fields are required
#[derive(Debug, Builder)]
#[builder(setter(into))]
pub struct CreateBooking {
    /// The ID of the user who made the booking
    pub(in crate::infrastructure) user_id: String,
    /// The ID of the room being booked
    pub(in crate::infrastructure) room_id: i64,
    /// The date of the booking
    pub(in crate::infrastructure) date: NaiveDate,
    /// The ID of the time slot being booked
    pub(in crate::infrastructure) time_id: i64,
    /// The status of the booking
    pub(in crate::infrastructure) status: enums::BookingStatus,
    /// The details of the booking
    pub(in crate::infrastructure) details: sqlx::types::Json<BookingDetails>,
}

/// Update booking struct for updating an existing booking.
///
/// This struct should be constructed via the [`UpdateBookingBuilder`] only.
/// All fields are optional to support partial updates
#[derive(Debug, Default, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct UpdateBooking {
    /// The ID of the user who made the booking
    pub(in crate::infrastructure) user_id: Option<String>,
    /// The ID of the room being booked
    pub(in crate::infrastructure) room_id: Option<i64>,
    /// The date of the booking
    pub(in crate::infrastructure) date: Option<NaiveDate>,
    /// The ID of the time slot being booked
    pub(in crate::infrastructure) time_id: Option<i64>,
    /// The status of the booking
    pub(in crate::infrastructure) status: Option<enums::BookingStatus>,
    /// The details of the booking
    pub(in crate::infrastructure) details: Option<sqlx::types::Json<BookingDetails>>,
}

/// Represents the details of a booking.
///
/// Stored in the database as a JSONB field.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum BookingDetails {
    /// Student bookings. Only applies for all status except `AdminBlockout`.
    Student {
        /// Purpose of the booking
        purpose: String,
        /// Attendees of the booking
        attendees: String,
        /// Requirements for the booking
        requirements: String,
    },
    /// Admin blockout bookings. Only applies for `AdminBlockout` status.
    AdminBlockout {
        /// The reason for the admin blockout
        reason: String,
    },
}
