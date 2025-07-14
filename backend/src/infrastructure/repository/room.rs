//! Room repository module for the backend.
//!
//! Houses database queries and interactions related to the rooms table.

use std::collections::HashMap;

use crate::{
    application::SettingsService,
    infrastructure::{models, services::availability_cache::AvailabilityCacheService},
};

use super::QueryOptions;

/// Room repository struct.
///
/// This struct is responsible for interacting with the rooms table in the database.
#[derive(Debug, Clone)]
pub struct RoomRepository {
    db: sqlx::PgPool,
    availability_cache_service: AvailabilityCacheService,
    settings_service: SettingsService,
}

impl RoomRepository {
    /// Creates a new instance of `RoomsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    /// - `availability_cache_service` - An instance of `AvailabilityCacheService` for managing availability cache.
    /// - `settings_service` - An instance of `SettingsService` for managing settings.
    ///
    /// # Returns
    /// A new instance of `RoomsRepository`.
    #[must_use]
    pub fn new(
        db: impl Into<sqlx::PgPool>,
        availability_cache_service: AvailabilityCacheService,
        settings_service: SettingsService,
    ) -> Self {
        Self {
            db: db.into(),
            availability_cache_service,
            settings_service,
        }
    }

    /// Creates a new room in the database.
    ///
    /// # Arguments
    /// - `room` - A reference to the room object to be created.
    ///
    /// # Returns
    /// A result with the room ID if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn insert(&self, room: models::CreateRoom) -> super::Result<i64> {
        if let Some(id) = room.id {
            // Explicit id provided: enforce uniqueness
            let rec = sqlx::query!(
                r#"
            INSERT INTO rooms (id, name)
            VALUES ($1, $2)
            RETURNING id
            "#,
                id,
                room.name,
            )
            .fetch_one(&self.db)
            .await?;

            // Update the availability cache for the new room
            if let Err(e) = self
                .availability_cache_service
                .update_range_with_settings(&self.settings_service)
                .await
            {
                tracing::warn!("Cache refresh failed: {e:?}");
            }

            Ok(rec.id)
        } else {
            // No id provided: auto-generate
            let rec = sqlx::query!(
                r#"
            INSERT INTO rooms (name)
            VALUES ($1)
            RETURNING id
            "#,
                room.name,
            )
            .fetch_one(&self.db)
            .await?;

            // Update the availability cache for the new room
            if let Err(e) = self
                .availability_cache_service
                .update_range_with_settings(&self.settings_service)
                .await
            {
                tracing::warn!("Cache refresh failed: {e:?}");
            }

            Ok(rec.id)
        }
    }

    /// Retrieves a room by its ID.
    ///
    /// # Arguments
    /// - `id` - The ID of the room to be retrieved.
    ///
    /// # Returns
    /// A result containing the room if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_id(&self, id: i64) -> super::Result<Option<models::Room>> {
        let room = sqlx::query_as!(
            models::Room,
            r#"
            SELECT *
            FROM rooms
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id,
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(room)
    }

    /// Retrieves a room by its ID, including deleted rooms.
    ///
    /// # Arguments
    /// - `id` - The ID of the room to be retrieved.
    ///
    /// # Returns
    /// A result containing the room if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_id_including_deleted(
        &self,
        id: i64,
    ) -> super::Result<Option<models::Room>> {
        let room = sqlx::query_as!(
            models::Room,
            r#"
            SELECT *
            FROM rooms
            WHERE id = $1
            "#,
            id,
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(room)
    }

    /// Retrieves multiple rooms from a list of IDs as a vec.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned vec.
    ///
    /// # Arguments
    /// - `ids` - A vector of room IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a vector of room objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_ids(&self, ids: &[i64]) -> super::Result<Vec<models::Room>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rooms = sqlx::query_as!(
            models::Room,
            r#"
            SELECT *
            FROM rooms
            WHERE id = ANY($1) AND deleted_at IS NULL
            "#,
            &ids[..],
        )
        .fetch_all(&self.db)
        .await?;
        Ok(rooms)
    }

    /// Retrieves multiple rooms from a list of IDs as a vec, including deleted rooms.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned vec.
    ///
    /// # Arguments
    /// - `ids` - A vector of room IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a vector of room objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_ids_including_deleted(
        &self,
        ids: &[i64],
    ) -> super::Result<Vec<models::Room>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rooms = sqlx::query_as!(
            models::Room,
            r#"
            SELECT *
            FROM rooms
            WHERE id = ANY($1)
            "#,
            &ids[..],
        )
        .fetch_all(&self.db)
        .await?;
        Ok(rooms)
    }

    /// Retrieves multiple rooms from a list of IDs as a hashmap.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned map.
    ///
    /// # Arguments
    /// - `ids` - A vector of room IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a hashmap of room IDs to their corresponding room objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_map_by_ids(&self, ids: &[i64]) -> super::Result<HashMap<i64, models::Room>> {
        let rooms = self.get_by_ids(ids).await?;

        Ok(rooms.into_iter().map(|room| (room.id, room)).collect())
    }

    /// Retrieves multiple rooms from a list of IDs as a hashmap, including deleted rooms.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned map.
    ///
    /// # Arguments
    /// - `ids` - A vector of room IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a hashmap of room IDs to their corresponding room objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_map_by_ids_including_deleted(
        &self,
        ids: &[i64],
    ) -> super::Result<HashMap<i64, models::Room>> {
        let rooms = self.get_by_ids_including_deleted(ids).await?;

        Ok(rooms.into_iter().map(|room| (room.id, room)).collect())
    }

    /// Retrieves all rooms from the database.
    ///
    /// # Returns
    /// A result containing a vector of all rooms.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all(&self, options: QueryOptions) -> super::Result<Vec<models::Room>> {
        let rooms = sqlx::query_as!(
            models::Room,
            r#"
            SELECT *
            FROM rooms
            WHERE deleted_at IS NULL
            LIMIT $1 OFFSET $2
            "#,
            options.limit,
            options.offset.unwrap_or(0),
        )
        .fetch_all(&self.db)
        .await?;

        Ok(rooms)
    }

    /// Deletes a room from the database.
    ///
    /// # Arguments
    /// - `id` - The ID of the room to be deleted.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn delete(&self, id: i64) -> super::Result<()> {
        let query = sqlx::query!(
            r#"
            UPDATE rooms
            SET deleted_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id,
        )
        .execute(&self.db)
        .await?;

        if query.rows_affected() == 0 {
            return Err(super::RepositoryError::NotFound);
        }

        // Update the availability cache for the new room
        if let Err(e) = self
            .availability_cache_service
            .update_range_with_settings(&self.settings_service)
            .await
        {
            tracing::warn!("Cache refresh failed: {e:?}");
        }

        Ok(())
    }
}
