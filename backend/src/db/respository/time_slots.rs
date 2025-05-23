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
    /// A result with the time slot ID if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_time_slot(&self, time_slot: models::CreateTimeSlot) -> anyhow::Result<i64> {
        let rec = sqlx::query!(
            r#"
            INSERT INTO time_slots (name, start_time, end_time, student_bookable)
            VALUES ($1, $2, $3, $4)
            RETURNING time_id
            "#,
            time_slot.name,
            time_slot.start_time,
            time_slot.end_time,
            time_slot.student_bookable
        )
        .fetch_one(self.db)
        .await?;

        Ok(rec.time_id)
    }

    /// Creates a new time slot with a specific ID in the database.
    ///
    /// Intended for use in testing.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to be created.
    /// - `time_slot` - A reference to the time slot object to be created.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_time_slot_with_id(
        &self,
        time_id: i64,
        time_slot: models::CreateTimeSlot,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO time_slots (time_id, name, start_time, end_time, student_bookable)
            VALUES ($1, $2, $3, $4, $5)
            "#,
            time_id,
            time_slot.name,
            time_slot.start_time,
            time_slot.end_time,
            time_slot.student_bookable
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
    pub async fn get_time_slot_by_id(&self, time_id: i64) -> anyhow::Result<models::TimeSlot> {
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

    /// Gets all time slots from the database.
    ///
    /// # Returns
    /// A result containing a vector of time slots if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if no time slots are found.
    pub async fn get_all_time_slots(&self) -> anyhow::Result<Vec<models::TimeSlot>> {
        let time_slots = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT * FROM time_slots
            "#
        )
        .fetch_all(self.db)
        .await?;

        Ok(time_slots)
    }

    /// Updates an existing time slot in the database.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to be updated.
    /// - `time_slot` - A reference to the time slot object containing the updated values.
    ///
    /// # Returns
    /// A result with a boolean indicating if the update was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the time slot is not found.
    pub async fn update_time_slot(
        &self,
        time_id: i64,
        time_slot: models::UpdateTimeSlot,
    ) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE time_slots
            SET name = COALESCE($1, name),
                start_time = COALESCE($2, start_time),
                end_time = COALESCE($3, end_time),
                student_bookable = COALESCE($4, student_bookable),
                updated_at = NOW()
            WHERE time_id = $5
            "#,
            time_slot.name,
            time_slot.start_time,
            time_slot.end_time,
            time_slot.student_bookable,
            time_id
        )
        .execute(self.db)
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Sets the student bookable status of a time slot.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to be updated.
    /// - `student_bookable` - The new bookable status.
    ///
    /// # Returns
    /// A result with a boolean indicating if the update was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the time slot is not found.
    pub async fn set_student_bookable(
        &self,
        time_id: i64,
        student_bookable: bool,
    ) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE time_slots
            SET student_bookable = $1, updated_at = NOW()
            WHERE time_id = $2
            "#,
            student_bookable,
            time_id
        )
        .execute(self.db)
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Deletes a time slot from the database.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to be deleted.
    ///
    /// # Returns
    /// A result with a boolean indicating if the deletion was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the time slot is not found.
    pub async fn delete_time_slot(&self, time_id: i64) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            DELETE FROM time_slots WHERE time_id = $1
            "#,
            time_id
        )
        .execute(self.db)
        .await?;

        Ok(query.rows_affected() > 0)
    }
}
