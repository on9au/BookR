//! Availability DTOs.

/// Unavailable dates query parameters.
#[derive(Debug, serde::Deserialize)]
pub struct UnavailableDatesQuery {
    /// The start date of the range to check for unavailable dates.
    pub from: chrono::NaiveDate,
    /// The end date of the range to check for unavailable dates.
    pub to: chrono::NaiveDate,
}

/// Available time slots query parameters.
#[derive(Debug, serde::Deserialize)]
pub struct AvailableTimeSlotsQuery {
    /// The date for which to retrieve available time slots.
    pub date: chrono::NaiveDate,
}

/// Available rooms query parameters.
#[derive(Debug, serde::Deserialize)]
pub struct AvailableRoomsQuery {
    /// The date for which to retrieve available rooms.
    pub date: chrono::NaiveDate,
    /// The time slot id for which to retrieve available rooms.
    #[serde(rename = "time-id")]
    pub time_id: i64,
}

/// Time slot availability status.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityTimeSlot {
    /// The time slot.
    pub time_slot: super::TimeSlotStudent,
    /// The availability status of the time slot.
    pub available: AvailabilityStatus,
}

/// Room availability status.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AvailabilityRoom {
    /// The room.
    pub room: super::RoomStudent,
    /// The availability status of the room.
    pub available: AvailabilityStatus,
}

/// Availability status enum DTO.
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
#[allow(missing_docs)]
pub enum AvailabilityStatus {
    Available,
    Unavailable,
}
