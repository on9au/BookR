//! Booking DTOs.
use std::collections::HashMap;

use chrono::NaiveDate;

/// List of Booking DTOs for student bookings.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BookingListStudent {
    /// List of bookings
    pub bookings: Vec<BookingStudent>,
    /// List of rooms referenced by the bookings
    // prevent duplicate room IDs in the list
    pub rooms: HashMap<i64, super::RoomStudent>,
    /// List of time slots referenced by the bookings
    // prevent duplicate time IDs in the list
    pub times: HashMap<i64, super::TimeSlotStudent>,
}

/// Booking Student DTO.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BookingStudent {
    /// Unique identifier for the booking as an integer
    pub id: i64,
    /// The room
    pub room_id: i64,
    /// The date of the booking
    pub date: NaiveDate,
    /// The time slot of the booking
    pub time_id: i64,
    /// The status of the booking
    pub status: BookingStatus,
    /// The details of the booking
    pub details: BookingDetails,
}

/// Detailed Booking DTO for specific booking information.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BookingDetailedStudent {
    /// Unique identifier for the booking as an integer
    pub id: i64,
    /// The room
    pub room: Option<super::RoomStudent>, // In case it no longer exists
    /// The date of the booking
    pub date: NaiveDate,
    /// The time slot of the booking
    pub time: Option<super::TimeSlotStudent>,
    /// The status of the booking
    pub status: BookingStatus,
    /// The details of the booking
    pub details: BookingDetails,
}

/// Booking Status enum DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub enum BookingStatus {
    /// Booking is pending approval
    Pending,
    /// Booking is approved
    Approved,
    /// Booking is rejected
    Rejected,
    /// Booking is cancelled
    Cancelled,
    /// Booking is considered a blockout created by an admin
    AdminBlockout,
}

/// Booking Details DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(tag = "type", content = "data")]
pub enum BookingDetails {
    /// Details for student bookings
    Student(BookingDetailsStudent),
    /// Details for admin blockout bookings
    AdminBlockout(BookingDetailsAdminBlockout),
}

/// Student bookings. Only applies for all status except `AdminBlockout`.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BookingDetailsStudent {
    /// Purpose of the booking
    pub purpose: String,
    /// Attendees of the booking
    pub attendees: String,
    /// Requirements for the booking
    pub requirements: String,
}

/// Admin blockout bookings. Only applies for `AdminBlockout` status.
#[derive(Debug, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct BookingDetailsAdminBlockout {
    /// The reason for the admin blockout
    pub reason: String,
}
