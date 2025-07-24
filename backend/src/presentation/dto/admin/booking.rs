//! Admin Booking DTOs.

use chrono::{DateTime, NaiveDate, Utc};

use crate::presentation::dto::{self, BookingDetails, BookingDetailsAdminBlockout, BookingStatus};

/// Booking Admin DTO.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookingAdmin {
    /// Unique identifier for the booking as an integer
    pub id: i64,
    /// User ID of the booking owner
    pub user_id: String,
    /// The room name
    pub room_name: String,
    /// The date of the booking
    pub date: NaiveDate,
    /// The time slot name of the booking
    pub time_slot_name: String,
    /// The status of the booking
    pub status: BookingStatus,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Detailed Admin Booking DTO for specific booking information.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookingDetailedAdmin {
    /// Unique identifier for the booking as an integer
    pub id: i64,
    /// The user of the booking owner
    pub user: dto::User,
    /// The room
    pub room: dto::RoomStudent,
    /// The date of the booking
    pub date: NaiveDate,
    /// The time slot of the booking
    pub time: dto::TimeSlotStudent,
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
#[serde(rename_all = "camelCase")]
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
#[serde(tag = "type", rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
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
