//! Room conversions.

use crate::{domain, infrastructure::models};

impl From<models::Room> for domain::Room {
    fn from(model: models::Room) -> Self {
        Self {
            id: model.id.into(),
            name: model.name,
            created_at: model.created_at,
        }
    }
}

impl From<domain::Room> for models::Room {
    fn from(room: domain::Room) -> Self {
        Self {
            id: room.id.into(),
            name: room.name,
            created_at: room.created_at,
            deleted_at: None,
        }
    }
}

impl From<domain::CreateRoom> for models::CreateRoom {
    fn from(create: domain::CreateRoom) -> Self {
        Self {
            id: create.id.map(Into::into),
            name: create.name,
        }
    }
}
