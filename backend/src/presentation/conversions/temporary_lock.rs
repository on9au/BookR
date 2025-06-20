//! Temporary Lock conversions.

use crate::{domain, presentation::dto};

impl From<(domain::TemporaryLock, domain::Room, domain::TimeSlot)> for dto::TemporaryLock {
    fn from(
        (lock, room, time_slot): (domain::TemporaryLock, domain::Room, domain::TimeSlot),
    ) -> Self {
        Self {
            id: lock.id.into(),
            room: room.into(),
            time_slot: time_slot.into(),
            date: lock.date.into(),
            expires_at: lock.expires_at.into(),
        }
    }
}
