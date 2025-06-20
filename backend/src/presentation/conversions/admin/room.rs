//! Admin Room conversions.

use crate::{domain, presentation::dto};

impl From<domain::Room> for dto::RoomAdmin {
    fn from(room: domain::Room) -> Self {
        Self {
            id: room.id.into(),
            name: room.name,
            created_at: room.created_at,
        }
    }
}

impl From<dto::CreateRoomAdmin> for domain::CreateRoom {
    fn from(create_room: dto::CreateRoomAdmin) -> Self {
        Self {
            id: None,
            name: create_room.name,
        }
    }
}
