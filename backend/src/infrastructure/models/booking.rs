//! Booking models for the database.
//!
//! Contains the booking struct, and related structs to interact with the database.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::enums;

/// Represents a booking in the system.
#[derive(Debug, FromRow)]
pub struct Booking {
    /// Unique identifier for the booking as an integer
    pub(in crate::infrastructure) id: i64,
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
    /// Created at timestamp
    pub(in crate::infrastructure) created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub(in crate::infrastructure) updated_at: DateTime<Utc>,
}

/// Create booking struct for creating a new booking.
#[derive(Debug)]
pub struct CreateBooking {
    /// Unique identifier for the booking as an integer
    pub(in crate::infrastructure) id: Option<i64>,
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
