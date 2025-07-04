//! Temporary Lock repository module for the backend.
//!
//! Houses database queries and interactions related to the temporary locks table.

use crate::{
    error::RepositoryError,
    infrastructure::{models, services::availability_cache::AvailabilityCacheService},
};

/// Booking repository struct.
///
/// This struct is responsible for interacting with the bookings table in the database.
#[derive(Debug, Clone)]
pub struct TemporaryLockRepository {
    db: sqlx::PgPool,
    availability_cache: AvailabilityCacheService,
}

impl TemporaryLockRepository {
    /// Creates a new instance of `TemporaryLockRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    /// - `availability_cache` - An instance of `AvailabilityCacheService` for caching availability data.
    ///
    /// # Returns
    /// An instance of `TemporaryLockRepository`.
    #[must_use]
    pub const fn new(db: sqlx::PgPool, availability_cache: AvailabilityCacheService) -> Self {
        Self {
            db,
            availability_cache,
        }
    }

    /// Creates a new temporary lock in the database.
    ///
    /// # Arguments
    /// - `lock` - The temporary lock to be created.
    ///
    /// # Returns
    /// A result with the temporary lock ID if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn insert(&self, lock: models::CreateTemporaryLock) -> super::Result<i64> {
        if let Some(id) = lock.id {
            // Explicit id provided: enforce uniqueness
            let rec = sqlx::query!(
                r#"
            INSERT INTO temporary_locks (id, user_id, room_id, time_id, date, expires_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id
            "#,
                id,
                lock.user_id,
                lock.room_id,
                lock.time_id,
                lock.date,
                lock.expires_at
            )
            .fetch_one(&self.db)
            .await?;

            self.availability_cache.update_for_date(lock.date).await?;

            Ok(rec.id)
        } else {
            // No id provided: auto-generate
            let rec = sqlx::query!(
                r#"
            INSERT INTO temporary_locks (user_id, room_id, time_id, date, expires_at)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
                lock.user_id,
                lock.room_id,
                lock.time_id,
                lock.date,
                lock.expires_at
            )
            .fetch_one(&self.db)
            .await?;

            self.availability_cache.update_for_date(lock.date).await?;

            Ok(rec.id)
        }
    }

    /// Get a lock by its ID.
    ///
    /// # Arguments
    /// - `id` - The ID of the temporary lock to be retrieved.
    ///
    /// # Returns
    /// A result containing the temporary lock if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails
    pub async fn get_by_id(&self, id: i64) -> super::Result<Option<models::TemporaryLock>> {
        let rec = sqlx::query_as!(
            models::TemporaryLock,
            r#"
            SELECT id, user_id, room_id, time_id, date, created_at, expires_at
            FROM temporary_locks
            WHERE id = $1
            "#,
            id,
        )
        .fetch_optional(&self.db)
        .await?;
        Ok(rec)
    }

    /// Gets all temporary locks on a specifc date.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve temporary locks.
    ///
    /// # Returns
    /// A result containing a vector of temporary locks if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_by_date(
        &self,
        date: chrono::NaiveDate,
    ) -> super::Result<Vec<models::TemporaryLock>> {
        let recs = sqlx::query_as!(
            models::TemporaryLock,
            r#"
            SELECT id, user_id, room_id, time_id, date, created_at, expires_at
            FROM temporary_locks
            WHERE date = $1
            "#,
            date,
        )
        .fetch_all(&self.db)
        .await?;
        Ok(recs)
    }

    /// Get all temporary locks on a specific date and time.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve temporary locks.
    /// - `time_id` - The time ID for which to retrieve temporary locks.
    ///
    /// # Returns
    /// A result containing a vector of temporary locks if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_by_date_and_time(
        &self,
        date: chrono::NaiveDate,
        time_id: i64,
    ) -> super::Result<Vec<models::TemporaryLock>> {
        let locks = sqlx::query_as!(
            models::TemporaryLock,
            r#"
            SELECT id, user_id, room_id, time_id, date, created_at, expires_at
            FROM temporary_locks
            WHERE date = $1 AND time_id = $2
            "#,
            date,
            time_id,
        )
        .fetch_all(&self.db)
        .await?;
        Ok(locks)
    }

    /// Get a specific temporary lock by date, time, and room.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve the temporary lock.
    /// - `time_id` - The time ID for which to retrieve the temporary lock.
    /// - `room_id` - The ID of the room for which to retrieve the temporary lock.
    ///
    /// # Returns
    /// A vec containing all the found temporary locks.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_date_time_and_room(
        &self,
        date: chrono::NaiveDate,
        time_id: i64,
        room_id: i64,
    ) -> super::Result<Vec<models::TemporaryLock>> {
        let rec = sqlx::query_as!(
            models::TemporaryLock,
            r#"
            SELECT id, user_id, room_id, time_id, date, created_at, expires_at
            FROM temporary_locks
            WHERE date = $1 AND time_id = $2 AND room_id = $3
            "#,
            date,
            time_id,
            room_id,
        )
        .fetch_all(&self.db)
        .await?;
        Ok(rec)
    }

    /// Deletes a temporary lock from the database.
    ///
    /// # Arguments
    /// - `id` - The ID of the temporary lock to be deleted.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn delete(&self, id: i64) -> super::Result<()> {
        let query = sqlx::query!(
            r#"
            DELETE FROM temporary_locks
            WHERE id = $1
            "#,
            id,
        )
        .execute(&self.db)
        .await?;

        if query.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}
