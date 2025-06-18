//! Room conversions.

use crate::{domain, presentation::dto};

impl From<domain::Room> for dto::RoomStudent {
    fn from(room: domain::Room) -> Self {
        Self {
            id: room.id.into(),
            name: room.name,
        }
    }
}
