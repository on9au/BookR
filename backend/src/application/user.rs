//! User Service module.

use std::sync::Arc;

use crate::{
    domain,
    error::{AppError, RepoInternalExt, RepoOptionExt, RepoResultExt},
    infrastructure::repository::{QueryOptions, UserRepository},
};

/// User Service struct.
#[derive(Debug, Clone)]
pub struct UserService {
    user_repo: Arc<UserRepository>,
}

impl UserService {
    /// Creates a new instance of `UserService`.
    ///
    /// # Arguments
    /// - `user_repo` - An instance of `UserRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `UserService`.
    pub fn new(user_repo: impl Into<Arc<UserRepository>>) -> Self {
        Self {
            user_repo: user_repo.into(),
        }
    }

    /// Get all users
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user making the request, used for authorization.
    ///
    /// # Returns
    /// A vec of all users in the system.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn get_all_users(&self, user: &domain::User) -> Result<Vec<domain::User>, AppError> {
        user.require_admin()?;

        let users: Vec<domain::User> = self
            .user_repo
            .get_all(QueryOptions::default())
            .await
            .map_repo_internal()?
            .into_iter()
            .map(Into::into)
            .collect();

        Ok(users)
    }

    /// Create a new user.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user making the request, used for authorization.
    /// - `create_user` - The user data to be created.
    ///
    /// # Returns
    /// The created user.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn create_user(
        &self,
        user: &domain::User,
        create_user: domain::CreateUser,
    ) -> Result<domain::User, AppError> {
        user.require_admin()?;

        let user_id: domain::UserId = self
            .user_repo
            .insert(create_user.into())
            .await
            .map_repo_internal()?
            .into();

        let user = self
            .user_repo
            .get_by_id(user_id.as_str())
            .await
            .map_repo_none(AppError::UserNotFound)?
            .into();

        Ok(user)
    }

    /// Get a user by their ID.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user making the request, used for authorization.
    /// - `user_id` - The ID of the user to be retrieved.
    ///
    /// # Returns
    /// The user with the specified ID, if it exists.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn get_user_by_id(
        &self,
        user: &domain::User,
        user_id: domain::UserId,
    ) -> Result<domain::User, AppError> {
        user.require_admin()?;

        let user: domain::User = self
            .user_repo
            .get_by_id(user_id.as_str())
            .await
            .map_repo_none(AppError::UserNotFound)?
            .into();

        Ok(user)
    }

    /// Save a user.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user making the request, used for authorization.
    /// - `modified_user` - The user to be saved.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails, or if the user cannot be found.
    pub async fn save_user(
        &self,
        user: &domain::User,
        modified_user: domain::User,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.user_repo
            .save(modified_user.into())
            .await
            .map_repo(AppError::UserNotFound)?;

        Ok(())
    }

    /// Delete a user by their ID.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user making the request, used for authorization.
    /// - `user_id` - The ID of the user to be deleted.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails, or if the user cannot be found.
    pub async fn delete_user(
        &self,
        user: &domain::User,
        user_id: domain::UserId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.user_repo
            .delete(user_id.as_str())
            .await
            .map_repo(AppError::UserNotFound)?;

        Ok(())
    }
}
