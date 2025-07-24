//! Time Slot DTOs.

use chrono::NaiveTime;

/// Time Slot DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimeSlotStudent {
    /// Unique identifier for the time slot as an integer
    pub id: i64,
    /// The name of the time slot
    pub name: String,
    /// The start time of the time slot
    pub start_time: NaiveTime,
    /// The end time of the time slot
    pub end_time: NaiveTime,
    /// Whether students can book this time slot
    pub student_bookable: bool,
}
