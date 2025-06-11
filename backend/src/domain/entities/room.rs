//! Room entity definition.

use chrono::{DateTime, Utc};

use crate::domain::RoomId;

/// Represents a room in the system.
#[derive(Debug)]
pub struct Room {
    /// Unique identifier for the room as an integer
    pub id: RoomId,
    /// The name of the room
    pub name: String,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Create room struct for creating a new room.
#[derive(Debug)]
pub struct CreateRoom {
    /// Unique identifier for the room as an integer
    pub id: Option<RoomId>,
    /// The name of the room
    pub name: String,
}
