//! Room DTOs.

/// Room DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomStudent {
    /// Unique identifier for the room as an integer
    pub id: i64,
    /// The name of the room
    pub name: String,
}
