//! Booking DTOs.
use chrono::NaiveDate;

/// Booking Student DTO.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookingStudent {
    /// Unique identifier for the booking as an integer
    pub id: i64,
    /// The room name
    pub room_name: String,
    /// The date of the booking
    pub date: NaiveDate,
    /// The time slot name of the booking
    pub time_slot_name: String,
    /// The status of the booking
    pub status: BookingStatus,
}

/// Detailed Booking DTO for specific booking information.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookingDetailedStudent {
    /// Unique identifier for the booking as an integer
    pub id: i64,
    /// The room
    pub room: super::RoomStudent,
    /// The date of the booking
    pub date: NaiveDate,
    /// The time slot of the booking
    pub time: super::TimeSlotStudent,
    /// The status of the booking
    pub status: BookingStatus,
    /// The details of the booking
    pub details: BookingDetails,
}

/// Booking Status enum DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
#[serde(tag = "type", content = "data")]
pub enum BookingDetails {
    /// Details for student bookings
    Student(BookingDetailsStudent),
    /// Details for admin blockout bookings
    AdminBlockout(BookingDetailsAdminBlockout),
}

/// Student bookings. Only applies for all status except `AdminBlockout`.
#[derive(Debug, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
pub struct BookingDetailsAdminBlockout {
    /// The reason for the admin blockout
    pub reason: String,
}

/// Create Booking for Student DTO
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateBookingStudent {
    /// The ID of the temporary lock
    pub lock_id: i64,
    /// The booking details
    pub details: BookingDetailsStudent,
}

/// Booking query parameters for pagination and sorting.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingQuery {
    /// Page number for pagination, 0-based indexing.
    pub page: Option<u64>,
    /// Number of items per page, default to 10
    pub limit: Option<u64>,
}
