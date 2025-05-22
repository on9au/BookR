//! Time slot repository module for the backend.
//!
//! Houses database queries and interactions related to the time slots table.

use crate::db::models;

/// Time slot repository struct.
///
/// This struct is responsible for interacting with the time slots table in the database.
#[derive(Debug)]
pub struct TimeSlotsRepository<'a> {
    db: &'a sqlx::PgPool,
}

impl<'a> TimeSlotsRepository<'a> {
    /// Creates a new instance of `TimeSlotsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `TimeSlotsRepository`.
    #[must_use]
    pub const fn new(db: &'a sqlx::PgPool) -> Self {
        Self { db }
    }

    /// Creates a new time slot in the database.
    ///
    /// # Arguments
    /// - `time_slot` - A reference to the time slot object to be created.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_time_slot(&self, time_slot: models::CreateTimeSlot) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO time_slots (name, start_time, end_time)
            VALUES ($1, $2, $3)
            "#,
            time_slot.name,
            time_slot.start_time,
            time_slot.end_time,
        )
        .execute(self.db)
        .await?;

        Ok(())
    }

    /// Retrieves a time slot by its ID.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to be retrieved.
    ///
    /// # Returns
    /// A result containing the time slot if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the time slot is not found.
    pub async fn get_time_slot_by_id(&self, time_id: u64) -> anyhow::Result<models::TimeSlot> {
        let time_slot = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT * FROM time_slots WHERE time_id = $1
            "#,
            time_id
        )
        .fetch_one(self.db)
        .await?;

        Ok(time_slot)
    }
}
