//! Booking DTOs.
use chrono::{DateTime, NaiveDate, Utc};
use serde::Deserialize;

use super::SortDir;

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
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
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

/// Student-facing filters for listing bookings (presentation layer),
#[derive(Debug, Clone, Default, Deserialize, utoipa::IntoParams)]
#[allow(missing_docs)]
#[serde(rename_all = "camelCase")]
pub struct StudentBookingQuery {
    pub offset: Option<u64>,
    pub limit: Option<u64>,

    pub sort: Option<BookingSortKey>,
    pub dir: Option<SortDir>,

    pub room_id: Option<i64>,

    /// Filter by booking date range (the scheduled date of the booking).
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,

    /// Filter by record lifecycle timestamps (auditing / admin use).
    pub created_from: Option<DateTime<Utc>>,
    pub created_to: Option<DateTime<Utc>>,
    pub updated_from: Option<DateTime<Utc>>,
    pub updated_to: Option<DateTime<Utc>>,

    /// Filter by booking status.
    pub status: Option<BookingStatus>,

    /// Free-text search across booking details (purpose/attendees/requirements or admin reason).
    /// Repository layer decides how to implement (e.g., ILIKE on `details::text`,
    /// tsvector over extracted fields, etc.).
    pub details_text_contains: Option<String>,

    /// Optional: restrict to a specific time slot id.
    /// (Useful for admin views scoped to one timeslot grid.)
    pub time_id: Option<i64>,

    pub with_count: Option<bool>,
}

/// Sort keys for booking lists (presentation layer),
#[derive(Debug, Clone, Copy, Default, Deserialize, utoipa::ToSchema)]
#[allow(missing_docs)]
#[serde(rename_all = "camelCase")]
pub enum BookingSortKey {
    /// Default for admin/audit pages.
    #[default]
    CreatedAt,

    /// Useful when reviewing most recently modified records.
    UpdatedAt,

    /// ID sorting, for stable pagination.
    Id,

    /// Calendar-oriented sorting.
    Date,

    /// Secondary calendar ordering key.
    TimeId,

    /// Entity identifiers for scoped admin views.
    UserId,
    RoomId,

    /// Business-state oriented view.
    Status,
}
