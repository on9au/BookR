//! Availability module for the backend.
//!
//! Houses database queries and interactions related to booking availabilities.

use crate::{error::RepositoryError, infrastructure::models};

/// Availability Query Service struct.
///
/// Read-only DB service for querying available time slots and rooms.
#[derive(Debug, Clone)]
pub struct AvailabilityQueryService {
    db: sqlx::PgPool,
}

impl AvailabilityQueryService {
    /// Creates a new instance of `AvailabilityQueryService`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `AvailabilityQueryService`.
    #[must_use]
    pub fn new(db: impl Into<sqlx::PgPool>) -> Self {
        Self { db: db.into() }
    }

    /// Returns unavailable dates in a specified range.
    ///
    /// # Arguments
    /// - `from` - The start date of the range.
    /// - `to` - The end date of the range.
    ///
    /// # Returns
    /// A vector of unavailable dates within the specified range.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the date range is invalid.
    pub async fn get_unavailable_dates_in_range(
        &self,
        from: chrono::NaiveDate,
        to: chrono::NaiveDate,
    ) -> super::Result<Vec<chrono::NaiveDate>> {
        let records = sqlx::query!(
            r#"
            SELECT d::date AS date
            FROM generate_series($1::date, $2::date, interval '1 day') d
            WHERE NOT EXISTS (
                SELECT 1
                FROM time_slots ts
                WHERE ts.student_bookable = TRUE
                  AND EXISTS (
                    SELECT 1
                    FROM rooms r
                    WHERE r.deleted_at IS NULL
                      AND NOT EXISTS (
                          SELECT 1 FROM bookings b
                          WHERE b.room_id = r.id
                            AND b.time_id = ts.id
                            AND b.date = d
                            AND b.status IN ('pending', 'approved', 'admin_blockout')
                      )
                      AND NOT EXISTS (
                          SELECT 1 FROM temporary_locks l
                          WHERE l.room_id = r.id
                            AND l.time_id = ts.id
                            AND l.date = d
                            AND l.expires_at > NOW()
                      )
                  )
            )
            "#,
            from,
            to
        )
        .fetch_all(&self.db)
        .await?;

        records
            .into_iter()
            .map(|r| r.date.ok_or(RepositoryError::Internal))
            .collect::<Result<Vec<_>, _>>()
    }

    /// Returns available time slots given a specific date.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve available time slots.
    ///
    /// # Returns
    /// A vector of available time slots for the specified date.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_available_time_slots(
        &self,
        date: chrono::NaiveDate,
    ) -> super::Result<Vec<models::TimeSlot>> {
        let times = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT DISTINCT *
            FROM time_slots
            WHERE student_bookable = TRUE
              AND EXISTS (
                SELECT 1
                FROM rooms r
                WHERE NOT EXISTS (
                    SELECT 1 FROM bookings b
                    WHERE b.room_id = r.id
                      AND b.time_id = time_slots.id
                      AND b.date = $1
                      AND b.status IN ('pending', 'approved', 'admin_blockout')
                )
                AND NOT EXISTS (
                    SELECT 1 FROM temporary_locks l
                    WHERE l.room_id = r.id
                      AND l.time_id = time_slots.id
                      AND l.date = $1
                      AND l.expires_at > NOW() -- not expired
                )
              )
            ORDER BY start_time
            "#,
            date
        )
        .fetch_all(&self.db)
        .await?;

        Ok(times)
    }

    /// Returns available rooms given a specific date and time slot.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve available rooms.
    /// - `time_id` - The time slot ID for which to retrieve available rooms.
    ///
    /// # Returns
    /// A vector of available rooms for the specified date and time slot.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_available_rooms(
        &self,
        date: chrono::NaiveDate,
        time_id: i64,
    ) -> super::Result<Vec<models::Room>> {
        let rooms = sqlx::query_as!(
            models::Room,
            r#"

            SELECT r.*
            FROM rooms r
            -- Where no active bookings exist
            WHERE NOT EXISTS (
                SELECT 1 FROM bookings b
                WHERE b.room_id = r.id
                  AND b.date = $1::DATE
                  AND b.time_id = $2
                  AND b.status IN ('pending', 'approved', 'admin_blockout')
            )
            -- And no temporary locks exist
            AND NOT EXISTS (
                SELECT 1 FROM temporary_locks l
                WHERE l.room_id = r.id
                  AND l.date = $1::DATE
                  AND l.time_id = $2
                  AND l.expires_at > NOW()
            )
            -- And the room is not deleted
            AND r.deleted_at IS NULL
            ORDER BY r.name;
            "#,
            date,
            time_id
        )
        .fetch_all(&self.db)
        .await?;
        Ok(rooms)
    }
}
