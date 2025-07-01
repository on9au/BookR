//! User Admin Service module.

use std::sync::Arc;

use crate::{
    domain,
    error::AdminServiceError,
    infrastructure::repository::{QueryOptions, UserRepository},
};

/// User Admin Service struct.
#[derive(Debug, Clone)]
pub struct UserAdminService {
    user_repo: Arc<UserRepository>,
}

impl UserAdminService {
    /// Creates a new instance of `UserAdminService`.
    ///
    /// # Arguments
    /// - `user_repo` - An instance of `UserRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `UserAdminService`.
    pub fn new(user_repo: impl Into<Arc<UserRepository>>) -> Self {
        Self {
            user_repo: user_repo.into(),
        }
    }

    /// Get all users
    ///
    /// # Returns
    /// A vec of all users in the system.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn get_all_users(&self) -> Result<Vec<domain::User>, AdminServiceError> {
        let users: Vec<domain::User> = self
            .user_repo
            .get_all(QueryOptions::default())
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        Ok(users)
    }

    /// Create a new user.
    ///
    /// # Arguments
    /// - `create_user` - The user data to be created.
    ///
    /// # Returns
    /// The created user.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn create_user(
        &self,
        create_user: domain::CreateUser,
    ) -> Result<domain::User, AdminServiceError> {
        let user_id: domain::UserId = self.user_repo.insert(create_user.into()).await?.into();

        let user = self
            .user_repo
            .get_by_id(user_id.as_str())
            .await?
            .ok_or(AdminServiceError::UserNotFound(user_id))?
            .into();

        Ok(user)
    }

    /// Get a user by their ID.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user to be retrieved.
    ///
    /// # Returns
    /// The user with the specified ID, if it exists.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn get_user_by_id(
        &self,
        user_id: domain::UserId,
    ) -> Result<Option<domain::User>, AdminServiceError> {
        let user: Option<domain::User> = self
            .user_repo
            .get_by_id(user_id.as_str())
            .await?
            .map(Into::into);

        Ok(user)
    }

    /// Save a user.
    ///
    /// # Arguments
    /// - `user` - The user to be saved.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails, or if the user cannot be found.
    pub async fn save_user(&self, user: domain::User) -> Result<(), AdminServiceError> {
        self.user_repo.save(user.into()).await?;

        Ok(())
    }

    /// Delete a user by their ID.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user to be deleted.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails, or if the user cannot be found.
    pub async fn delete_user(&self, user_id: domain::UserId) -> Result<(), AdminServiceError> {
        self.user_repo.delete(user_id.as_str()).await?;

        Ok(())
    }
}
