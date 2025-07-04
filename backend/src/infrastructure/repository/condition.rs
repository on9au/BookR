//! Condition repository module for the backend.
//!
//! Houses database queries and interactions related to the conditions table.

use crate::infrastructure::models;

use super::QueryOptions;

/// Condition repository struct.
///
/// This struct is responsible for interacting with the conditions table in the database.
#[derive(Debug, Clone)]
pub struct ConditionRepository {
    db: sqlx::PgPool,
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
    pub const fn new(db: sqlx::PgPool) -> Self {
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
        let max_order =
            sqlx::query_scalar!("SELECT MAX(sort_order) FROM conditions WHERE deleted_at IS NULL")
                .fetch_one(&self.db)
                .await?
                .unwrap_or(0);

        if let Some(id) = condition.id {
            // Explicit id provided: enforce uniqueness
            let rec = sqlx::query!(
                r#"
            INSERT INTO conditions (id, description, sort_order)
            VALUES ($1, $2, $3)
            RETURNING id
            "#,
                id,
                condition.description,
                max_order + 1, // Increment sort order
            )
            .fetch_one(&self.db)
            .await?;
            Ok(rec.id)
        } else {
            // No id provided: auto-generate
            let rec = sqlx::query!(
                r#"
            INSERT INTO conditions (description, sort_order)
            VALUES ($1, $2)
            RETURNING id
            "#,
                condition.description,
                max_order + 1, // Increment sort order
            )
            .fetch_one(&self.db)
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
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id,
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(condition)
    }

    /// Swaps the `sort_order` of two conditions.
    async fn swap_sort_order(
        &self,
        id_a: i64,
        order_a: i64,
        id_b: i64,
        order_b: i64,
    ) -> super::Result<()> {
        let mut tx = self.db.begin().await?;

        sqlx::query!(
            "UPDATE conditions SET sort_order = $1 WHERE id = $2",
            order_b,
            id_a
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            "UPDATE conditions SET sort_order = $1 WHERE id = $2",
            order_a,
            id_b
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    /// Moves the condition **up** in the sort order.
    ///
    /// # Arguments
    /// - `id` - The ID of the condition to be moved up.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the condition cannot be moved up.
    pub async fn move_condition_up(&self, id: i64) -> super::Result<()> {
        let current = sqlx::query!("SELECT id, sort_order FROM conditions WHERE id = $1", id)
            .fetch_one(&self.db)
            .await?;

        let neighbor = sqlx::query!(
            "SELECT id, sort_order FROM conditions
             WHERE sort_order < $1 AND deleted_at IS NULL
             ORDER BY sort_order DESC
             LIMIT 1",
            current.sort_order
        )
        .fetch_optional(&self.db)
        .await?;

        if let Some(neighbor) = neighbor {
            self.swap_sort_order(
                current.id,
                current.sort_order,
                neighbor.id,
                neighbor.sort_order,
            )
            .await?;
        }

        Ok(())
    }

    /// Moves the condition **down** in the sort order.
    ///
    /// # Arguments
    /// - `id` - The ID of the condition to be moved down.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the condition cannot be moved down.
    pub async fn move_condition_down(&self, id: i64) -> super::Result<()> {
        let current = sqlx::query!("SELECT id, sort_order FROM conditions WHERE id = $1", id)
            .fetch_one(&self.db)
            .await?;

        let neighbor = sqlx::query!(
            "SELECT id, sort_order FROM conditions
             WHERE sort_order > $1 AND deleted_at IS NULL
             ORDER BY sort_order ASC
             LIMIT 1",
            current.sort_order
        )
        .fetch_optional(&self.db)
        .await?;

        if let Some(neighbor) = neighbor {
            self.swap_sort_order(
                current.id,
                current.sort_order,
                neighbor.id,
                neighbor.sort_order,
            )
            .await?;
        }

        Ok(())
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
            WHERE deleted_at IS NULL
            ORDER BY sort_order ASC, created_at ASC
            LIMIT $1 OFFSET $2
            "#,
            options.limit,
            options.offset.unwrap_or(0),
        )
        .fetch_all(&self.db)
        .await?;

        Ok(conditions)
    }

    /// Save a booking to the database.
    ///
    /// # Note
    /// This ignores the `sort_order` field and only updates the `description`.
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
        .fetch_optional(&self.db)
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
            UPDATE conditions
            SET deleted_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id,
        )
        .execute(&self.db)
        .await?;

        if query.rows_affected() == 0 {
            return Err(super::RepositoryError::NotFound);
        }

        Ok(())
    }
}
