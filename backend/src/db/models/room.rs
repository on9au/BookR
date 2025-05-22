//! Room models for the database.
//!
//! Contains the room struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use sqlx::FromRow;

/// Represents a room in the system.
#[derive(Debug, FromRow)]
pub struct Room {
    /// Unique identifier for the room as an integer
    pub room_id: i64,
    /// The name of the room
    pub name: String,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Create room struct for creating a new room.
#[derive(Debug)]
pub struct CreateRoom {
    /// The name of the room
    pub name: String,
}

/// Update room struct for updating an existing room.
#[derive(Debug)]
pub struct UpdateRoom {
    /// The name of the room
    pub name: Option<String>,
}
