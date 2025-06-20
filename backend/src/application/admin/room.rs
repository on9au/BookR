//! Room Admin Service module.

use crate::{
    domain::{self, RoomId},
    error::AdminServiceError,
    infrastructure::repository::RoomRepository,
};
use std::sync::Arc;

/// Room Admin Service struct.
#[derive(Debug, Clone)]
pub struct RoomAdminService {
    room_repo: Arc<RoomRepository>,
}

impl RoomAdminService {
    /// Creates a new instance of `RoomAdminService`.
    ///
    /// # Arguments
    /// - `room_repo` - An instance of `RoomRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `RoomAdminService`.
    pub fn new(room_repo: impl Into<Arc<RoomRepository>>) -> Self {
        Self {
            room_repo: room_repo.into(),
        }
    }

    /// Create a new room.
    ///
    /// # Arguments
    /// - `name` - The name of the room.
    ///
    /// # Returns
    /// The ID of the created room.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_room(&self, name: String) -> Result<RoomId, AdminServiceError> {
        let room = domain::CreateRoom { id: None, name };
        let id = self.room_repo.insert(room.into()).await?.into();
        Ok(id)
    }

    /// Delete a room by its ID.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to delete.
    ///
    /// # Errors
    /// Returns an error if the room cannot be found or if the deletion fails.
    pub async fn delete_room(&self, room_id: RoomId) -> Result<(), AdminServiceError> {
        self.room_repo.delete(room_id.into()).await?;
        Ok(())
    }
}
