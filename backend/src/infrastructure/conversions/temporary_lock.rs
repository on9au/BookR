//! Temporary lock comversions.

use crate::{domain, infrastructure::models};

impl From<models::TemporaryLock> for domain::TemporaryLock {
    fn from(model: models::TemporaryLock) -> Self {
        Self {
            id: model.id.into(),
            user_id: model.user_id.into(),
            room_id: model.room_id.into(),
            time_id: model.time_id.into(),
            date: model.date.into(),
            created_at: model.created_at,
            expires_at: model.expires_at.into(),
        }
    }
}

impl From<domain::TemporaryLock> for models::TemporaryLock {
    fn from(entity: domain::TemporaryLock) -> Self {
        Self {
            id: entity.id.into(),
            user_id: entity.user_id.into(),
            room_id: entity.room_id.into(),
            time_id: entity.time_id.into(),
            date: entity.date.into(),
            created_at: entity.created_at,
            expires_at: entity.expires_at.into(),
        }
    }
}

impl From<domain::CreateTemporaryLock> for models::CreateTemporaryLock {
    fn from(entity: domain::CreateTemporaryLock) -> Self {
        Self {
            id: entity.id.map(Into::into),
            user_id: entity.user_id.into(),
            room_id: entity.room_id.into(),
            time_id: entity.time_id.into(),
            date: entity.date.into(),
            expires_at: entity.expires_at.into(),
        }
    }
}
