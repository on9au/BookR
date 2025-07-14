//! Time slot repository module for the backend.
//!
//! Houses database queries and interactions related to the time slots table.

use std::collections::HashMap;

use crate::{
    application::SettingsService,
    error::RepositoryError,
    infrastructure::{models, services::availability_cache::AvailabilityCacheService},
};

use super::QueryOptions;

/// Time slot repository struct.
///
/// This struct is responsible for interacting with the time slots table in the database.
#[derive(Debug, Clone)]
pub struct TimeSlotRepository {
    db: sqlx::PgPool,
    availability_cache_service: AvailabilityCacheService,
    settings_service: SettingsService,
}

impl TimeSlotRepository {
    /// Creates a new instance of `TimeSlotsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    /// - `availability_cache_service` - An instance of `AvailabilityCacheService` for managing availability cache.
    /// - `settings_service` - An instance of `SettingsService` for managing settings.
    ///
    /// # Returns
    /// A new instance of `TimeSlotsRepository`.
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

    /// Creates a new time slot in the database.
    ///
    /// # Arguments
    /// - `time_slot` - A reference to the time slot object to be created.
    ///
    /// # Returns
    /// A result with the time slot ID if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn insert(&self, time_slot: models::CreateTimeSlot) -> super::Result<i64> {
        if let Some(id) = time_slot.id {
            // Explicit id provided: enforce uniqueness
            let rec = sqlx::query!(
                r#"
            INSERT INTO time_slots (id, name, start_time, end_time, student_bookable)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
                id,
                time_slot.name,
                time_slot.start_time,
                time_slot.end_time,
                time_slot.student_bookable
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
            INSERT INTO time_slots (name, start_time, end_time, student_bookable)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
                time_slot.name,
                time_slot.start_time,
                time_slot.end_time,
                time_slot.student_bookable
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

    /// Retrieves a time slot by its ID.
    ///
    /// # Arguments
    /// - `id` - The ID of the time slot to be retrieved.
    ///
    /// # Returns
    /// A result containing the time slot if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the time slot is not found.
    pub async fn get_by_id(&self, id: i64) -> super::Result<Option<models::TimeSlot>> {
        let time_slot = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT * 
            FROM time_slots 
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(time_slot)
    }

    /// Retrieves a time slot by its ID, including deleted ones.
    ///
    /// # Arguments
    /// - `id` - The ID of the time slot to be retrieved.
    ///
    /// # Returns
    /// A result containing the time slot if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the time slot is not found.
    pub async fn get_by_id_including_deleted(
        &self,
        id: i64,
    ) -> super::Result<Option<models::TimeSlot>> {
        let time_slot = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT * 
            FROM time_slots 
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(time_slot)
    }

    /// Retrieves multiple time slots from a list of IDs as a vec.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned vec.
    ///
    /// # Arguments
    /// - `ids` - A vector of time slot IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a vector of time slot objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_ids(&self, ids: &[i64]) -> super::Result<Vec<models::TimeSlot>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rooms = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT *
            FROM time_slots
            WHERE id = ANY($1) AND deleted_at IS NULL
            "#,
            &ids[..],
        )
        .fetch_all(&self.db)
        .await?;
        Ok(rooms)
    }

    /// Retrieves multiple time slots from a list of IDs as a vec, including deleted ones.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned vec.
    ///
    /// # Arguments
    /// - `ids` - A vector of time slot IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a vector of time slot objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_ids_including_deleted(
        &self,
        ids: &[i64],
    ) -> super::Result<Vec<models::TimeSlot>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let rooms = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT *
            FROM time_slots
            WHERE id = ANY($1)
            "#,
            &ids[..],
        )
        .fetch_all(&self.db)
        .await?;
        Ok(rooms)
    }

    /// Retrieves multiple time slot from a list of IDs as a hashmap.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned map.
    ///
    /// # Arguments
    /// - `ids` - A vector of time slot IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a hashmap of time slot IDs to their corresponding time slot objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_map_by_ids(
        &self,
        ids: &[i64],
    ) -> super::Result<HashMap<i64, models::TimeSlot>> {
        let rooms = self.get_by_ids(ids).await?;

        Ok(rooms.into_iter().map(|room| (room.id, room)).collect())
    }

    /// Retrieves multiple time slot from a list of IDs as a hashmap, including deleted time slots.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned map.
    ///
    /// # Arguments
    /// - `ids` - A vector of time slot IDs to be retrieved.
    ///
    /// # Returns
    /// A result containing a hashmap of time slot IDs to their corresponding time slot objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_map_by_ids_including_deleted(
        &self,
        ids: &[i64],
    ) -> super::Result<HashMap<i64, models::TimeSlot>> {
        let rooms = self.get_by_ids_including_deleted(ids).await?;

        Ok(rooms.into_iter().map(|room| (room.id, room)).collect())
    }

    /// Gets all time slots from the database.
    ///
    /// # Returns
    /// A result containing a vector of time slots if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if no time slots are found.
    pub async fn get_all(&self, options: QueryOptions) -> super::Result<Vec<models::TimeSlot>> {
        let time_slots = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT * FROM time_slots
            WHERE deleted_at IS NULL
            ORDER BY start_time, end_time
            LIMIT $1 OFFSET $2
            "#,
            options.limit,
            options.offset.unwrap_or(0),
        )
        .fetch_all(&self.db)
        .await?;

        Ok(time_slots)
    }

    /// Save a time slot to the database.
    ///
    /// # Arguments
    /// - `time_slot` - The time slot object to be saved.
    ///
    /// # Returns
    /// ID of the saved time slot if successful.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn save(&self, time_slot: models::TimeSlot) -> super::Result<i64> {
        let query = sqlx::query!(
            r#"
            UPDATE time_slots
            SET name = $1, start_time = $2, end_time = $3, student_bookable = $4
            WHERE id = $5 AND deleted_at IS NULL
            RETURNING id
            "#,
            time_slot.name,
            time_slot.start_time,
            time_slot.end_time,
            time_slot.student_bookable,
            time_slot.id
        )
        .fetch_optional(&self.db)
        .await?;

        // Update the availability cache for the new room
        if let Err(e) = self
            .availability_cache_service
            .update_range_with_settings(&self.settings_service)
            .await
        {
            tracing::warn!("Cache refresh failed: {e:?}");
        }

        query.map_or_else(|| Err(RepositoryError::NotFound), |rec| Ok(rec.id))
    }

    /// Deletes a time slot from the database.
    ///
    /// # Arguments
    /// - `id` - The ID of the time slot to be deleted.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn delete(&self, id: i64) -> super::Result<()> {
        let query = sqlx::query!(
            r#"
            UPDATE time_slots
            SET deleted_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id
        )
        .execute(&self.db)
        .await?;

        if query.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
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
