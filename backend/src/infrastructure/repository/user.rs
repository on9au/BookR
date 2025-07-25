//! User repository module for the backend.
//!
//! Houses database queries and interactions related to the users table.

#![allow(clippy::cast_possible_wrap)]

use crate::{error::RepositoryError, infrastructure::models};

use super::QueryOptions;

/// Users repository struct.
///
/// This struct is responsible for interacting with the users table in the database.
#[derive(Debug, Clone)]
pub struct UserRepository {
    db: sqlx::PgPool,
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
    pub fn new(db: impl Into<sqlx::PgPool>) -> Self {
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
    pub async fn insert(&self, user: models::CreateUser) -> super::Result<String> {
        sqlx::query!(
            r#"
            INSERT INTO users (id, name, password_hash, role)
            VALUES ($1, $2, $3, $4)
            RETURNING id
            "#,
            user.id,
            user.name,
            user.password_hash,
            user.role as _,
        )
        .fetch_one(&self.db)
        .await?;

        Ok(user.id)
    }

    /// Retrieves a user by their ID.
    ///
    /// # Arguments
    /// - `id` - The ID of the user to be retrieved.
    ///
    /// # Returns
    /// A result containing the user object if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_by_id(&self, id: impl AsRef<str>) -> super::Result<Option<models::User>> {
        let user: Option<models::User> = sqlx::query_as!(
            models::User,
            r#"
            SELECT id, name, password_hash, role as "role: _", created_at, updated_at
            FROM users WHERE id = $1
            "#,
            id.as_ref()
        )
        .fetch_optional(&self.db)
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
    pub async fn get_all(&self, options: QueryOptions) -> super::Result<Vec<models::User>> {
        let users: Vec<models::User> = sqlx::query_as!(
            models::User,
            r#"
            SELECT id, name, password_hash, role as "role: _", created_at, updated_at
            FROM users
            LIMIT $1 OFFSET $2
            "#,
            options.limit.map(|l| l as i64),
            options.offset.map_or(0, |l| l as i64),
        )
        .fetch_all(&self.db)
        .await?;

        Ok(users)
    }

    /// Save an user to the database.
    ///
    /// # Arguments
    /// - `user` - The user object to be saved.
    ///
    /// # Returns
    /// ID of the saved user if successful.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn save(&self, user: models::User) -> super::Result<String> {
        let query = sqlx::query!(
            r#"
            UPDATE users
            SET name = $1, password_hash = $2, role = $3, updated_at = NOW()
            WHERE id = $4
            RETURNING id
            "#,
            user.name,
            user.password_hash,
            user.role as _,
            user.id
        )
        .fetch_optional(&self.db)
        .await?;

        query.map_or_else(|| Err(RepositoryError::NotFound), |rec| Ok(rec.id))
    }

    /// Deletes a user from the database.
    ///
    /// # Arguments
    /// - `id` - The ID of the user to be deleted.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn delete(&self, id: impl AsRef<str>) -> super::Result<()> {
        let query = sqlx::query!(
            r#"
            DELETE FROM users
            WHERE id = $1
            "#,
            id.as_ref()
        )
        .execute(&self.db)
        .await?;

        if query.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}
