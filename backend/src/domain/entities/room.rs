//! Room entity definition.

use chrono::{DateTime, Utc};

use crate::domain::RoomId;

/// Represents a room in the system.
#[derive(Debug, PartialEq, Eq)]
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

impl Room {
    /// Rename the room.
    ///
    /// # Arguments
    /// - `new_name` - The new name for the room.
    pub fn rename(&mut self, new_name: impl Into<String>) {
        self.name = new_name.into();
    }
}
