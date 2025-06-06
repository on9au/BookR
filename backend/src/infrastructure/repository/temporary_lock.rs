//! Temporary Lock repository module for the backend.
//!
//! Houses database queries and interactions related to the temporary locks table.

use std::sync::Arc;

use crate::infrastructure::models;

/// Booking repository struct.
///
/// This struct is responsible for interacting with the bookings table in the database.
#[derive(Debug)]
pub struct TemporaryLockRepository {
    db: Arc<sqlx::PgPool>,
}

impl TemporaryLockRepository {
    /// Creates a new instance of `TemporaryLockRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// An instance of `TemporaryLockRepository`.
    #[must_use]
    pub const fn new(db: Arc<sqlx::PgPool>) -> Self {
        Self { db }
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
    pub async fn create_temporary_lock(
        &self,
        lock: models::CreateTemporaryLock,
    ) -> anyhow::Result<i64> {
        let rec = sqlx::query!(
            r#"
            INSERT INTO temporary_locks (user_id, room_id, time_id, date)
            VALUES ($1, $2, $3, $4)
            RETURNING lock_id
            "#,
            lock.user_id,
            lock.room_id,
            lock.time_id,
            lock.date,
        )
        .fetch_one(self.db.as_ref())
        .await?;
        Ok(rec.lock_id)
    }

    /// Get a specific temporary lock from the database.
    ///
    /// # Arguments
    /// - `lock_id` - The ID of the temporary lock to be retrieved.
    ///
    /// # Returns
    /// A result containing the temporary lock if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails
    pub async fn get_temporary_lock(
        &self,
        lock_id: i64,
    ) -> anyhow::Result<Option<models::TemporaryLock>> {
        let rec = sqlx::query_as!(
            models::TemporaryLock,
            r#"
            SELECT lock_id, user_id, room_id, time_id, date, created_at, expires_at
            FROM temporary_locks
            WHERE lock_id = $1
            "#,
            lock_id,
        )
        .fetch_optional(self.db.as_ref())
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
    pub async fn get_temporary_locks_by_date(
        &self,
        date: chrono::NaiveDate,
    ) -> anyhow::Result<Vec<models::TemporaryLock>> {
        let recs = sqlx::query_as!(
            models::TemporaryLock,
            r#"
            SELECT lock_id, user_id, room_id, time_id, date, created_at, expires_at
            FROM temporary_locks
            WHERE date = $1
            "#,
            date,
        )
        .fetch_all(self.db.as_ref())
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
    pub async fn get_temporary_locks_by_date_and_time(
        &self,
        date: chrono::NaiveDate,
        time_id: i64,
    ) -> anyhow::Result<Vec<models::TemporaryLock>> {
        let recs = sqlx::query_as!(
            models::TemporaryLock,
            r#"
            SELECT lock_id, user_id, room_id, time_id, date, created_at, expires_at
            FROM temporary_locks
            WHERE date = $1 AND time_id = $2
            "#,
            date,
            time_id,
        )
        .fetch_all(self.db.as_ref())
        .await?;
        Ok(recs)
    }

    /// Deletes a temporary lock from the database.
    ///
    /// # Arguments
    /// - `lock_id` - The ID of the temporary lock to be deleted.
    ///
    /// # Returns
    /// A result indicating success or failure of the operation.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn delete_temporary_lock(&self, lock_id: i64) -> anyhow::Result<bool> {
        let rec = sqlx::query!(
            r#"
            DELETE FROM temporary_locks
            WHERE lock_id = $1
            "#,
            lock_id,
        )
        .execute(self.db.as_ref())
        .await?;
        // If no rows were affected, the lock was not found.
        Ok(rec.rows_affected() > 0)
    }

    /// Check if a temporary lock expired
    ///
    /// # Arguments
    /// - `lock_id` - The ID of the temporary lock to be checked.
    ///
    /// # Returns
    /// A result indicating whether the lock has expired or not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn is_temporary_lock_expired(&self, lock_id: i64) -> anyhow::Result<bool> {
        let rec = sqlx::query!(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM temporary_locks
                WHERE lock_id = $1 AND date < NOW()
            ) AS expired
            "#,
            lock_id,
        )
        .fetch_one(self.db.as_ref())
        .await?;
        Ok(rec.expired.unwrap_or(false))
    }
}
