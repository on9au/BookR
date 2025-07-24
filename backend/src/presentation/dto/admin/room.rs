//! Admin Room DTOs.

use chrono::{DateTime, Utc};

/// Admin Room DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomAdmin {
    /// Unique identifier for the room as an integer
    pub id: i64,
    /// The name of the room
    pub name: String,
    /// Creation timestamp of the room
    pub created_at: DateTime<Utc>,
}

/// Admin Create Room DTO
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateRoomAdmin {
    /// The name of the room to be created
    pub name: String,
}
