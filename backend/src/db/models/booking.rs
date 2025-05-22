//! Booking models for the database.
//!
//! Contains the booking struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use sqlx::FromRow;

use super::enums;

/// Represents a booking in the system.
#[derive(Debug, FromRow)]
pub struct Booking {
    /// Unique identifier for the booking as an integer
    pub booking_id: u64,
    /// The ID of the user who made the booking
    pub user_id: String,
    /// The ID of the room being booked
    pub room_id: u64,
    /// The ID of the time slot being booked
    pub time_slot_id: u64,
    /// The status of the booking
    pub status: enums::BookingStatus,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Create booking struct for creating a new booking.
#[derive(Debug)]
pub struct CreateBooking {
    /// The ID of the user who made the booking
    pub user_id: String,
    /// The ID of the room being booked
    pub room_id: u64,
    /// The ID of the time slot being booked
    pub time_slot_id: u64,
    /// The status of the booking
    pub status: enums::BookingStatus,
}

/// Update booking struct for updating an existing booking.
#[derive(Debug)]
pub struct UpdateBooking {
    /// The ID of the user who made the booking
    pub user_id: Option<String>,
    /// The ID of the room being booked
    pub room_id: Option<u64>,
    /// The ID of the time slot being booked
    pub time_slot_id: Option<u64>,
    /// The status of the booking
    pub status: Option<enums::BookingStatus>,
}
