//! Time slot repository module for the backend.
//!
//! Houses database queries and interactions related to the time slots table.

use std::sync::Arc;

use crate::infrastructure::models;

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
        .fetch_one(self.db.as_ref())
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
        .execute(self.db.as_ref())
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
    pub async fn get_time_slot_by_id(
        &self,
        time_id: i64,
    ) -> anyhow::Result<Option<models::TimeSlot>> {
        let time_slot = sqlx::query_as!(
            models::TimeSlot,
            r#"
            SELECT * FROM time_slots WHERE time_id = $1
            "#,
            time_id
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
    pub async fn get_all_time_slots(
        &self,
        options: QueryOptions,
    ) -> anyhow::Result<Vec<models::TimeSlot>> {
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
        .execute(self.db.as_ref())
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
        .execute(self.db.as_ref())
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
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::models;
    use crate::infrastructure::repository::test_utils::insert_test_time_slot;

    /// Test for creating a time slot and retrieving it by ID.
    #[sqlx::test]
    async fn test_create_time_slot(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = TimeSlotRepository::new(pool);

        let time_slot = models::CreateTimeSlotBuilder::default()
            .name("Test Time Slot".to_string())
            .start_time(chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap())
            .end_time(chrono::NaiveTime::from_hms_opt(10, 0, 0).unwrap())
            .student_bookable(true)
            .build()
            .unwrap();

        let time_id = repo.create_time_slot(time_slot).await.unwrap();
        let fetched_time_slot = repo.get_time_slot_by_id(time_id).await.unwrap().unwrap();

        assert_eq!(fetched_time_slot.time_id, time_id);
        assert_eq!(fetched_time_slot.name, "Test Time Slot");
        assert_eq!(
            fetched_time_slot.start_time,
            chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap()
        );
        assert_eq!(
            fetched_time_slot.end_time,
            chrono::NaiveTime::from_hms_opt(10, 0, 0).unwrap()
        );
        assert!(fetched_time_slot.student_bookable);
    }

    /// Test for updating a time slot.
    #[sqlx::test]
    async fn test_update_time_slot(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = TimeSlotRepository::new(pool.clone());

        let time_id = insert_test_time_slot(pool).await;

        let updated_time_slot = models::UpdateTimeSlotBuilder::default()
            .name("Updated Time Slot".to_string())
            .student_bookable(false)
            .build()
            .unwrap();

        let updated = repo
            .update_time_slot(time_id, updated_time_slot)
            .await
            .unwrap();

        assert!(updated);

        let fetched_time_slot = repo.get_time_slot_by_id(time_id).await.unwrap().unwrap();
        assert_eq!(fetched_time_slot.name, "Updated Time Slot");
        assert!(!fetched_time_slot.student_bookable);
    }

    /// Test for deleting a time slot.
    #[sqlx::test]
    async fn test_delete_time_slot(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = TimeSlotRepository::new(pool.clone());

        let time_id = insert_test_time_slot(pool).await;

        let deleted = repo.delete_time_slot(time_id).await.unwrap();

        assert!(deleted);

        let fetched_time_slot = repo.get_time_slot_by_id(time_id).await.unwrap();
        assert!(fetched_time_slot.is_none());
    }

    /// Test for retrieving all time slots.
    #[sqlx::test]
    async fn test_get_all_time_slots(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = TimeSlotRepository::new(pool.clone());

        let time_id = insert_test_time_slot(pool).await;

        let time_slots = repo.get_all_time_slots(QueryOptions::new()).await.unwrap();

        assert_eq!(time_slots.len(), 1);
        assert_eq!(time_slots[0].time_id, time_id);
    }

    /// Test for setting student bookable status.
    #[sqlx::test]
    async fn test_set_student_bookable(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = TimeSlotRepository::new(pool.clone());

        let time_id = insert_test_time_slot(pool).await;

        let updated = repo.set_student_bookable(time_id, false).await.unwrap();

        assert!(updated);

        let fetched_time_slot = repo.get_time_slot_by_id(time_id).await.unwrap().unwrap();
        assert!(!fetched_time_slot.student_bookable);
    }
}
