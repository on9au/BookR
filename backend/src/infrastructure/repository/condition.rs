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
    pub async fn insert(&self, condition: models::CreateCondition) -> super::Result<i64> {
        if let Some(id) = condition.id {
            // Explicit id provided: enforce uniqueness
            let rec = sqlx::query!(
                r#"
            INSERT INTO conditions (id, description)
            VALUES ($1, $2)
            RETURNING id
            "#,
                id,
                condition.description,
            )
            .fetch_one(self.db.as_ref())
            .await?;
            Ok(rec.id)
        } else {
            // No id provided: auto-generate
            let rec = sqlx::query!(
                r#"
            INSERT INTO conditions (description)
            VALUES ($1)
            RETURNING id
            "#,
                condition.description,
            )
            .fetch_one(self.db.as_ref())
            .await?;
            Ok(rec.id)
        }
    }

    /// Retrieves a condition by its ID.
    ///
    /// # Arguments
    /// - `id` - The ID of the condition to be retrieved.
    ///
    /// # Returns
    /// A result containing the condition if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_id(&self, id: i64) -> super::Result<Option<models::Condition>> {
        let condition = sqlx::query_as!(
            models::Condition,
            r#"
            SELECT *
            FROM conditions
            WHERE id = $1
            "#,
            id,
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
    pub async fn get_all(&self, options: QueryOptions) -> super::Result<Vec<models::Condition>> {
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

    /// Save a booking to the database.
    ///
    /// # Arguments
    /// - `condition` - The condition object to be saved.
    ///
    /// # Returns
    /// ID of the saved condition if successful.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn save(&self, condition: models::Condition) -> super::Result<i64> {
        let query = sqlx::query!(
            r#"
            UPDATE conditions
            SET description = $1
            WHERE id = $2
            RETURNING id
            "#,
            condition.description,
            condition.id,
        )
        .fetch_optional(self.db.as_ref())
        .await?;

        query.map_or_else(|| Err(super::RepositoryError::NotFound), |rec| Ok(rec.id))
    }

    /// Deletes a condition from the database.
    ///
    /// # Arguments
    /// - `id` - The ID of the condition to be deleted.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn delete(&self, id: i64) -> super::Result<()> {
        let query = sqlx::query!(
            r#"
            DELETE FROM conditions
            WHERE id = $1
            "#,
            id,
        )
        .execute(self.db.as_ref())
        .await?;

        if query.rows_affected() == 0 {
            return Err(super::RepositoryError::NotFound);
        }

        Ok(())
    }
}
