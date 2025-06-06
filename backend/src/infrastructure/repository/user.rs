//! User repository module for the backend.
//!
//! Houses database queries and interactions related to the users table.

use std::sync::Arc;

use crate::infrastructure::models;

use super::QueryOptions;

/// Users repository struct.
///
/// This struct is responsible for interacting with the users table in the database.
#[derive(Debug)]
pub struct UserRepository {
    db: Arc<sqlx::PgPool>,
}

impl UserRepository {
    /// Creates a new instance of `UsersRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `UsersRepository`.
    #[must_use]
    pub fn new(db: impl Into<Arc<sqlx::PgPool>>) -> Self {
        Self { db: db.into() }
    }

    /// Creates a new user in the database.
    ///
    /// # Arguments
    /// - `user` - A reference to the user object to be created.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_user(&self, user: models::CreateUser) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO users (user_id, name, password_hash, role)
            VALUES ($1, $2, $3, $4)
            "#,
            user.user_id,
            user.name,
            user.password_hash,
            user.role as _,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(())
    }

    /// Retrieves a user by their ID.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user to be retrieved.
    ///
    /// # Returns
    /// A result containing the user object if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_user_by_id(
        &self,
        user_id: impl AsRef<str>,
    ) -> anyhow::Result<Option<models::User>> {
        let user: Option<models::User> = sqlx::query_as!(
            models::User,
            r#"
            SELECT user_id, name, password_hash, role as "role: _", created_at, updated_at
            FROM users WHERE user_id = $1
            "#,
            user_id.as_ref()
        )
        .fetch_optional(self.db.as_ref())
        .await?;

        Ok(user)
    }

    /// Retrieves all users from the database.
    ///
    /// # Returns
    /// A result containing a vector of user objects.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_users(&self, options: QueryOptions) -> anyhow::Result<Vec<models::User>> {
        let users: Vec<models::User> = sqlx::query_as!(
            models::User,
            r#"
            SELECT user_id, name, password_hash, role as "role: _", created_at, updated_at
            FROM users
            LIMIT $1 OFFSET $2
            "#,
            options.limit,
            options.offset.unwrap_or(0),
        )
        .fetch_all(self.db.as_ref())
        .await?;

        Ok(users)
    }

    /// Updates a user in the database.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user to be updated.
    /// - `user` - A reference to the update user object.
    ///
    /// # Returns
    /// A result with a boolean indicating if the update was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn update_user(
        &self,
        user_id: impl AsRef<str>,
        user: models::UpdateUser,
    ) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE users
            SET
                name = COALESCE($1, name),
                password_hash = COALESCE($2, password_hash),
                role = COALESCE($3, role),
                updated_at = NOW()
            WHERE user_id = $4
            "#,
            user.name.as_deref(),
            user.password_hash.as_deref(),
            user.role as _,
            user_id.as_ref()
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Deletes a user from the database.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user to be deleted.
    ///
    /// # Returns
    /// A result with a boolean indicating if the user was deleted (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn delete_user(&self, user_id: impl AsRef<str>) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            DELETE FROM users
            WHERE user_id = $1
            "#,
            user_id.as_ref()
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::infrastructure::repository::test_utils::insert_test_user;

    use super::*;

    /// Test for creating a user and retrieving it by ID.
    #[sqlx::test]
    async fn test_create_user(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = UserRepository::new(pool.clone());

        let user_id = insert_test_user(pool).await;
        let user = repo.get_user_by_id(&user_id).await.unwrap();
        assert!(user.is_some());
    }

    /// Test for updating a user in the database.
    #[sqlx::test]
    async fn test_update_user(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = UserRepository::new(pool.clone());

        let user_id = insert_test_user(pool).await;

        let updated_user = models::UpdateUserBuilder::default()
            .name("Updated User".to_string())
            .build()
            .unwrap();

        let result = repo.update_user(&user_id, updated_user).await.unwrap();
        assert!(result);
    }

    /// Test for deleting a user from the database.
    #[sqlx::test]
    async fn test_delete_user(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = UserRepository::new(pool.clone());

        let user_id = insert_test_user(pool).await;

        let result = repo.delete_user(&user_id).await.unwrap();
        assert!(result);

        let user = repo.get_user_by_id(&user_id).await.unwrap();
        assert!(user.is_none());
    }

    /// Test for retrieving all users from the database.
    #[sqlx::test]
    async fn test_get_all_users(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = UserRepository::new(pool.clone());

        let user_id = insert_test_user(pool).await;

        let users = repo.get_all_users(QueryOptions::new()).await.unwrap();
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].user_id, user_id);
    }
}
