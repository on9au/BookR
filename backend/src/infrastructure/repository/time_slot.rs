//! Time slot repository module for the backend.
//!
//! Houses database queries and interactions related to the time slots table.

use std::sync::Arc;

use crate::{error::RepositoryError, infrastructure::models};

use super::QueryOptions;

/// Time slot repository struct.
///
/// This struct is responsible for interacting with the time slots table in the database.
#[derive(Debug)]
pub struct TimeSlotRepository {
    db: Arc<sqlx::PgPool>,
}

impl TimeSlotRepository {
    /// Creates a new instance of `TimeSlotsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `TimeSlotsRepository`.
    #[must_use]
    pub const fn new(db: Arc<sqlx::PgPool>) -> Self {
        Self { db }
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
            .fetch_one(self.db.as_ref())
            .await?;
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
            .fetch_one(self.db.as_ref())
            .await?;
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
            SELECT * FROM time_slots WHERE id = $1
            "#,
            id
        )
        .fetch_optional(self.db.as_ref())
        .await?;

        Ok(time_slot)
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
            ORDER BY start_time, end_time
            LIMIT $1 OFFSET $2
            "#,
            options.limit,
            options.offset.unwrap_or(0),
        )
        .fetch_all(self.db.as_ref())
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
            WHERE id = $5
            RETURNING id
            "#,
            time_slot.name,
            time_slot.start_time,
            time_slot.end_time,
            time_slot.student_bookable,
            time_slot.id
        )
        .fetch_optional(self.db.as_ref())
        .await?;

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
            DELETE FROM time_slots WHERE id = $1
            "#,
            id
        )
        .execute(self.db.as_ref())
        .await?;

        if query.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}
