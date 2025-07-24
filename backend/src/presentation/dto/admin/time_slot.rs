//! Admin Time Slot DTOs.

use chrono::{DateTime, NaiveTime, Utc};

/// Admin Time Slot DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimeSlotAdmin {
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
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Admin Time Slot Change student bookable status DTO
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimeSlotAdminChangeStudentBookable {
    /// Whether the time slot is bookable by students
    pub student_bookable: bool,
}

/// Create Time Slot Admin DTO
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateTimeSlotAdmin {
    /// The name of the time slot to be created
    pub name: String,
    /// The start time of the time slot
    pub start_time: NaiveTime,
    /// The end time of the time slot
    pub end_time: NaiveTime,
    /// Whether students can book this time slot
    pub student_bookable: bool,
}
