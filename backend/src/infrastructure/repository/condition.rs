//! Condition repository module for the backend.
//!
//! Houses database queries and interactions related to the conditions table.

use std::sync::Arc;

use crate::infrastructure::models;

use super::QueryOptions;

/// Condition repository struct.
///
/// This struct is responsible for interacting with the conditions table in the database.
#[derive(Debug)]
pub struct ConditionRepository {
    db: Arc<sqlx::PgPool>,
}

impl ConditionRepository {
    /// Creates a new instance of `ConditionsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `ConditionsRepository`.
    #[must_use]
    pub const fn new(db: Arc<sqlx::PgPool>) -> Self {
        Self { db }
    }

    /// Creates a new condition in the database.
    ///
    /// # Arguments
    /// - `condition` - A reference to the condition object to be created.
    ///
    /// # Returns
    /// A result with the condition ID if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_condition(
        &self,
        condition: models::CreateCondition,
    ) -> anyhow::Result<i64> {
        let rec = sqlx::query!(
            r#"
            INSERT INTO conditions (description)
            VALUES ($1)
            RETURNING condition_id
            "#,
            condition.description,
        )
        .fetch_one(self.db.as_ref())
        .await?;

        Ok(rec.condition_id)
    }

    /// Creates a new condition with a specific ID in the database.
    ///
    /// Intended for use in testing.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to be created.
    /// - `condition` - A reference to the condition object to be created.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_condition_with_id(
        &self,
        condition_id: i64,
        condition: models::CreateCondition,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO conditions (condition_id, description)
            VALUES ($1, $2)
            "#,
            condition_id,
            condition.description,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(())
    }

    /// Retrieves a condition by its ID.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to be retrieved.
    ///
    /// # Returns
    /// A result containing the condition if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_condition_by_id(
        &self,
        condition_id: i64,
    ) -> anyhow::Result<Option<models::Condition>> {
        let condition = sqlx::query_as!(
            models::Condition,
            r#"
            SELECT *
            FROM conditions
            WHERE condition_id = $1
            "#,
            condition_id,
        )
        .fetch_optional(self.db.as_ref())
        .await?;

        Ok(condition)
    }

    /// Retrieves all conditions from the database.
    ///
    /// # Returns
    /// A result containing a vector of all conditions.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_conditions(
        &self,
        options: QueryOptions,
    ) -> anyhow::Result<Vec<models::Condition>> {
        let conditions = sqlx::query_as!(
            models::Condition,
            r#"
            SELECT *
            FROM conditions
            LIMIT $1 OFFSET $2
            "#,
            options.limit,
            options.offset.unwrap_or(0),
        )
        .fetch_all(self.db.as_ref())
        .await?;

        Ok(conditions)
    }

    /// Updates a condition in the database.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to be updated.
    /// - `condition` - A reference to the condition object containing the updated values.
    ///
    /// # Returns
    /// A result with a boolean indicating if the update was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn update_condition(
        &self,
        condition_id: i64,
        condition: models::UpdateCondition,
    ) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE conditions
            SET description = COALESCE($1, description)
            WHERE condition_id = $2
            "#,
            condition.description,
            condition_id,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Deletes a condition from the database.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to be deleted.
    ///
    /// # Returns
    /// A result with a boolean indicating if the deletion was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn delete_condition(&self, condition_id: i64) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            DELETE FROM conditions
            WHERE condition_id = $1
            "#,
            condition_id,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::{models, repository::test_utils::insert_test_condition};

    /// Test for creating a condition and fetching it by all conditions.
    #[sqlx::test]
    async fn test_create_condition(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = ConditionRepository::new(pool);

        let condition = models::CreateConditionBuilder::default()
            .description("Test Condition".to_string())
            .build()
            .unwrap();

        repo.create_condition(condition).await.unwrap();

        let conditions = repo.get_all_conditions(QueryOptions::new()).await.unwrap();
        assert_eq!(conditions.len(), 1);
        assert_eq!(conditions[0].description, "Test Condition");
    }

    /// Test for updating a condition.
    #[sqlx::test]
    async fn test_update_condition(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = ConditionRepository::new(pool.clone());

        let condition_id = insert_test_condition(pool.clone()).await;

        let updated_condition = models::UpdateConditionBuilder::default()
            .description("Updated Condition".to_string())
            .build()
            .unwrap();

        repo.update_condition(condition_id, updated_condition)
            .await
            .unwrap();

        let condition = repo.get_condition_by_id(condition_id).await.unwrap();
        assert_eq!(condition.unwrap().description, "Updated Condition");
    }

    /// Test for deleting a condition.
    #[sqlx::test]
    async fn test_delete_condition(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = ConditionRepository::new(pool.clone());

        let condition_id = insert_test_condition(pool).await;

        repo.delete_condition(condition_id).await.unwrap();

        let condition = repo.get_condition_by_id(condition_id).await.unwrap();
        assert!(condition.is_none());
    }
}
