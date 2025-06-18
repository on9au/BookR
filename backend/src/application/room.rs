//! Room service module.

use std::{collections::HashMap, sync::Arc};

use crate::{
    domain,
    error::RoomServiceError,
    infrastructure::repository::{QueryOptions, RoomRepository},
};

/// Room service struct.
#[derive(Debug, Clone)]
pub struct RoomService {
    room_repository: Arc<RoomRepository>,
}

impl RoomService {
    /// Creates a new instance of `RoomService`.
    ///
    /// # Arguments
    /// - `room_repository` - An instance of `RoomRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `RoomService`.
    pub fn new(room_repository: impl Into<Arc<RoomRepository>>) -> Self {
        Self {
            room_repository: room_repository.into(),
        }
    }

    /// Get all rooms.
    ///
    /// # Returns
    /// A vec of all rooms.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_rooms(&self) -> Result<Vec<domain::Room>, RoomServiceError> {
        Ok(self
            .room_repository
            .get_all(QueryOptions::default())
            .await?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// Get a room by its ID.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to retrieve.
    ///
    /// # Returns
    /// An instance of `Room` if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_room_by_id(
        &self,
        room_id: domain::RoomId,
    ) -> Result<Option<domain::Room>, RoomServiceError> {
        Ok(self
            .room_repository
            .get_by_id(room_id.into())
            .await?
            .map(Into::into))
    }

    /// Get a map of room IDs to room for a list of room IDs.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned map.
    ///
    /// # Arguments
    /// - `room_ids` - A slice of room IDs to retrieve.
    ///
    /// # Returns
    /// A map of room IDs to rooms.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_rooms_by_ids(
        &self,
        room_ids: &[domain::RoomId],
    ) -> Result<HashMap<domain::RoomId, domain::Room>, RoomServiceError> {
        let room_ids: Vec<i64> = room_ids.iter().map(Into::into).collect();

        let rooms = self
            .room_repository
            .get_map_by_ids(&room_ids)
            .await?
            .into_iter()
            .map(|(id, room)| (id.into(), room.into()))
            .collect();

        Ok(rooms)
    }
}
