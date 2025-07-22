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

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use crate::{
        application::{RoomService, SettingsService},
        domain::{RoomId, User, UserId, UserRole},
        error::AppError,
        infrastructure::{
            repository::{RoomRepository, SettingsRepository},
            services::{
                availability_cache::AvailabilityCacheService,
                availability_query::AvailabilityQueryService,
            },
        },
    };
    use sqlx::PgPool;

    fn make_admin_user() -> User {
        User {
            id: UserId::from("ADMIN"),
            name: "Admin".to_string(),
            role: UserRole::Admin,
            password_hash: "dummy".into(),
            session_hash: OnceLock::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    fn make_student_user() -> User {
        User {
            id: UserId::from("STUDENT"),
            name: "Student".to_string(),
            role: UserRole::Student,
            password_hash: "dummy".into(),
            session_hash: OnceLock::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    fn make_service(pool: PgPool) -> RoomService {
        let settings_repo = Arc::new(SettingsRepository::new(pool.clone()));
        let availability_query = AvailabilityQueryService::new(pool.clone());
        let availability_cache = AvailabilityCacheService::new(pool.clone(), availability_query);
        let settings_service = SettingsService::new(settings_repo);
        let repo = Arc::new(RoomRepository::new(
            pool,
            availability_cache,
            settings_service,
        ));
        RoomService::new(repo)
    }

    #[sqlx::test]
    async fn create_and_fetch_room(pool: PgPool) {
        let service = make_service(pool);
        let admin = make_admin_user();

        let id = service.create_room(&admin, "Room A".into()).await.unwrap();

        let room = service.get_room_by_id(id).await.unwrap();
        assert_eq!(room.name, "Room A");

        let all = service.get_all_rooms().await.unwrap();
        assert!(all.iter().any(|r| r.id == id));
    }

    #[sqlx::test]
    async fn create_room_fails_for_non_admin(pool: PgPool) {
        let service = make_service(pool);
        let student = make_student_user();

        let result = service.create_room(&student, "Forbidden Room".into()).await;
        assert!(matches!(result, Err(AppError::Forbidden)));
    }

    #[sqlx::test]
    async fn delete_room_and_fetch_including_deleted(pool: PgPool) {
        let service = make_service(pool);
        let admin = make_admin_user();

        let id = service
            .create_room(&admin, "Temporary Room".into())
            .await
            .unwrap();
        service.delete_room(&admin, id).await.unwrap();

        let included = service.get_room_by_id_including_deleted(id).await.unwrap();
        assert_eq!(included.name, "Temporary Room");

        let by_id = service.get_room_by_id(id).await;
        assert!(matches!(by_id, Err(AppError::RoomNotFound)));
    }

    #[sqlx::test]
    async fn get_rooms_by_ids_excludes_missing(pool: PgPool) {
        let service = make_service(pool.clone());
        let admin = make_admin_user();

        let id1 = service.create_room(&admin, "Room1".into()).await.unwrap();
        let id2 = service.create_room(&admin, "Room2".into()).await.unwrap();
        let fake_id = RoomId::from(9999_i64);

        let result = service
            .get_rooms_by_ids(&[id1, id2, fake_id])
            .await
            .unwrap();

        assert_eq!(result.len(), 2);
        assert!(result.contains_key(&id1));
        assert!(result.contains_key(&id2));
        assert!(!result.contains_key(&fake_id));
    }

    #[sqlx::test]
    async fn delete_room_fails_for_student(pool: PgPool) {
        let service = make_service(pool);
        let admin = make_admin_user();
        let student = make_student_user();

        let id = service
            .create_room(&admin, "Privileged".into())
            .await
            .unwrap();
        let result = service.delete_room(&student, id).await;

        assert!(matches!(result, Err(AppError::Forbidden)));
    }
}
