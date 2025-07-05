//! Room service module.

use std::{collections::HashMap, sync::Arc};

use crate::{
    domain,
    error::{AppError, RepoInternalExt, RepoOptionExt, RepoResultExt},
    infrastructure::repository::{QueryOptions, RoomRepository},
};

/// Room service struct.
#[derive(Debug, Clone)]
pub struct RoomService {
    room_repo: Arc<RoomRepository>,
}

impl RoomService {
    /// Creates a new instance of `RoomService`.
    ///
    /// # Arguments
    /// - `room_repo` - An instance of `RoomRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `RoomService`.
    pub fn new(room_repo: impl Into<Arc<RoomRepository>>) -> Self {
        Self {
            room_repo: room_repo.into(),
        }
    }

    /// Get all rooms.
    ///
    /// # Returns
    /// A vec of all rooms.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_rooms(&self) -> Result<Vec<domain::Room>, AppError> {
        Ok(self
            .room_repo
            .get_all(QueryOptions::default())
            .await
            .map_repo_internal()?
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
    pub async fn get_room_by_id(&self, room_id: domain::RoomId) -> Result<domain::Room, AppError> {
        Ok(self
            .room_repo
            .get_by_id(room_id.into())
            .await
            .map_repo_none(AppError::RoomNotFound)?
            .into())
    }

    /// Get a room by its ID, including deleted rooms.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to retrieve.
    ///
    /// # Returns
    /// An instance of `Room` if found, including deleted rooms.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_room_by_id_including_deleted(
        &self,
        room_id: domain::RoomId,
    ) -> Result<domain::Room, AppError> {
        Ok(self
            .room_repo
            .get_by_id_including_deleted(room_id.into())
            .await
            .map_repo_none(AppError::RoomNotFound)?
            .into())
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
    ) -> Result<HashMap<domain::RoomId, domain::Room>, AppError> {
        let room_ids: Vec<i64> = room_ids.iter().map(Into::into).collect();

        let rooms = self
            .room_repo
            .get_map_by_ids(&room_ids)
            .await
            .map_repo_internal()?
            .into_iter()
            .map(|(id, room)| (id.into(), room.into()))
            .collect();

        Ok(rooms)
    }

    /// Get a map of room IDs to room for a list of room IDs, including deleted rooms.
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
    pub async fn get_rooms_by_ids_including_deleted(
        &self,
        room_ids: &[domain::RoomId],
    ) -> Result<HashMap<domain::RoomId, domain::Room>, AppError> {
        let room_ids: Vec<i64> = room_ids.iter().map(Into::into).collect();

        let rooms = self
            .room_repo
            .get_map_by_ids_including_deleted(&room_ids)
            .await
            .map_repo_internal()?
            .into_iter()
            .map(|(id, room)| (id.into(), room.into()))
            .collect();

        Ok(rooms)
    }

    /// Create a new room.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user creating the room.
    /// - `name` - The name of the room.
    ///
    /// # Returns
    /// The ID of the created room.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_room(
        &self,
        user: &domain::User,
        name: String,
    ) -> Result<domain::RoomId, AppError> {
        user.require_admin()?;

        let room = domain::CreateRoom { id: None, name };
        let id = self
            .room_repo
            .insert(room.into())
            .await
            .map_repo_internal()?
            .into();

        Ok(id)
    }

    /// Delete a room by its ID.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user deleting the room.
    /// - `room_id` - The ID of the room to delete.
    ///
    /// # Errors
    /// Returns an error if the room cannot be found or if the deletion fails.
    pub async fn delete_room(
        &self,
        user: &domain::User,
        room_id: domain::RoomId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.room_repo
            .delete(room_id.into())
            .await
            .map_repo(AppError::RoomNotFound)?;

        Ok(())
    }
}
