//! Availability Query Service module for the backend.
//!
//! Houses database queries and interactions related to booking availabilities.

use crate::infrastructure::models;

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
            WITH free_slots AS (
              SELECT DISTINCT ts.id
              FROM time_slots ts
              JOIN rooms r ON r.deleted_at IS NULL
              LEFT JOIN bookings b ON
                b.room_id = r.id
                AND b.time_id = ts.id
                AND b.date = $1
                AND b.status IN ('pending', 'approved', 'admin_blockout')
              LEFT JOIN temporary_locks l ON
                l.room_id = r.id
                AND l.time_id = ts.id
                AND l.date = $1
                AND l.expires_at > NOW()
              WHERE
                ts.student_bookable = TRUE
                AND b.id IS NULL
                AND l.id IS NULL
            )
            SELECT * FROM time_slots
            WHERE id IN (SELECT id FROM free_slots)
            ORDER BY start_time;"#,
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
