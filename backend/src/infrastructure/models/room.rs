//! Room models for the database.
//!
//! Contains the room struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use sqlx::FromRow;

/// Represents a room in the system.
#[derive(Debug, FromRow)]
pub struct Room {
    /// Unique identifier for the room as an integer
    pub(in crate::infrastructure) id: i64,
    /// The name of the room
    pub(in crate::infrastructure) name: String,
    /// Created at timestamp
    pub(in crate::infrastructure) created_at: DateTime<Utc>,
    #[allow(dead_code)]
    /// Deleted at timestamp, if the room is deleted
    pub(in crate::infrastructure) deleted_at: Option<DateTime<Utc>>,
}

/// Create room struct for creating a new room.
#[derive(Debug)]
pub struct CreateRoom {
    /// Unique identifier for the room as an integer
    pub(in crate::infrastructure) id: Option<i64>,
    /// The name of the room
    pub(in crate::infrastructure) name: String,
}
