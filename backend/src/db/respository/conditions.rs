//! Condition repository module for the backend.
//!
//! Houses database queries and interactions related to the conditions table.

use crate::db::models;

/// Condition repository struct.
///
/// This struct is responsible for interacting with the conditions table in the database.
#[derive(Debug)]
pub struct ConditionsRepository<'a> {
    db: &'a sqlx::PgPool,
}

impl<'a> ConditionsRepository<'a> {
    /// Creates a new instance of `ConditionsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `ConditionsRepository`.
    #[must_use]
    pub const fn new(db: &'a sqlx::PgPool) -> Self {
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
        .fetch_one(self.db)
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
        .execute(self.db)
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
        .fetch_optional(self.db)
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
    pub async fn get_all_conditions(&self) -> anyhow::Result<Vec<models::Condition>> {
        let conditions = sqlx::query_as!(
            models::Condition,
            r#"
            SELECT *
            FROM conditions
            "#,
        )
        .fetch_all(self.db)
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
        .execute(self.db)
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
        .execute(self.db)
        .await?;

        Ok(query.rows_affected() > 0)
    }
}
