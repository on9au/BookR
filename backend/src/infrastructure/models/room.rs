//! Room models for the database.
//!
//! Contains the room struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use derive_builder::Builder;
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
///
/// This struct should be constructed via the [`CreateRoomBuilder`] only.
/// All fields are required
#[derive(Debug, Builder)]
#[builder(setter(into))]
pub struct CreateRoom {
    /// The name of the room
    pub(in crate::infrastructure) name: String,
}

/// Update room struct for updating an existing room.
///
/// This struct should be constructed via the [`UpdateRoomBuilder`] only.
/// All fields are optional to support partial updates
#[derive(Debug, Default, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct UpdateRoom {
    /// The name of the room
    pub(in crate::infrastructure) name: Option<String>,
}
