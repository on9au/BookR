//! Admin Booking DTOs.

use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};

use crate::presentation::dto::{BookingDetails, BookingDetailsAdminBlockout, BookingStatus};

/// List of Booking DTOs for admin bookings.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BookingListAdmin {
    /// List of bookings
    pub bookings: Vec<BookingAdmin>,
    /// List of rooms referenced by the bookings
    // prevent duplicate room IDs in the list
    pub rooms: HashMap<i64, super::RoomAdmin>,
    /// List of time slots referenced by the bookings
    // prevent duplicate time IDs in the list
    pub times: HashMap<i64, super::TimeSlotAdmin>,
}

/// Booking Admin DTO.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BookingAdmin {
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
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Detailed Admin Booking DTO for specific booking information.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct BookingDetailedAdmin {
    /// Unique identifier for the booking as an integer
    pub id: i64,
    /// The room
    pub room: Option<super::RoomAdmin>, // In case it no longer exists
    /// The date of the booking
    pub date: NaiveDate,
    /// The time slot of the booking
    pub time: Option<super::TimeSlotAdmin>,
    /// The status of the booking
    pub status: BookingStatus,
    /// The details of the booking
    pub details: BookingDetails,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Admin Booking Blockout Creator DTO
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
pub struct BookingBlockoutAdminCreator {
    /// The date of the booking blockout
    pub date: NaiveDate,
    /// The time slot of the booking blockout
    pub time_id: i64,
    /// The room for the booking blockout
    pub room_id: i64,
    /// The recurrence setting for the blockout
    pub recurrence: BlockoutRecurrence,
    /// The reason for the blockout
    pub reason: BookingDetailsAdminBlockout,
}

/// Admin Booking Blockout Recurrence Enum
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum BlockoutRecurrence {
    /// No recurrence, single blockout
    None,
    /// Daily recurrence
    Daily {
        /// Last date of the blockout series (inclusive)
        end_date: NaiveDate,
        /// Interval in days for the blockout series
        interval: u32,
    },
    /// Weekly recurrence
    Weekly {
        /// Last date of the blockout series (inclusive, only included if the weekday is selected)
        end_date: NaiveDate,
        /// Interval in weeks for the blockout series
        interval: u32,
        /// Weekdays to repeat the blockout
        weekdays: Vec<WeekdayDto>,
    },
}

/// Weekday DTO for serialization and deserialization
#[derive(Debug, Clone, Copy, serde::Deserialize, PartialEq, Eq, utoipa::ToSchema, Hash)]
#[allow(missing_docs)] // self explanatory
pub enum WeekdayDto {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}
