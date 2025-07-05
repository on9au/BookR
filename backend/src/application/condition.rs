//! Condition Service module.

use crate::{
    domain::{self},
    error::{AppError, RepoInternalExt, RepoOptionExt, RepoResultExt},
    infrastructure::repository::{ConditionRepository, QueryOptions},
};
use std::sync::Arc;

/// Condition Service struct.
#[derive(Debug, Clone)]
pub struct ConditionService {
    condition_repo: Arc<ConditionRepository>,
}

impl ConditionService {
    /// Creates a new instance of `ConditionService`.
    ///
    /// # Arguments
    /// - `condition_repo` - An instance of `ConditionRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `ConditionService`.
    pub fn new(condition_repo: impl Into<Arc<ConditionRepository>>) -> Self {
        Self {
            condition_repo: condition_repo.into(),
        }
    }

    /// Get all conditions.
    ///
    /// # Returns
    /// A vec of `domain::Condition` instances.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_conditions(&self) -> Result<Vec<domain::Condition>, AppError> {
        let conditions = self
            .condition_repo
            .get_all(QueryOptions::new())
            .await
            .map_repo_internal()?;
        Ok(conditions.into_iter().map(Into::into).collect())
    }

    /// Get a condition by its ID.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to retrieve.
    ///
    /// # Returns
    /// An instance of `domain::Condition`.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_condition_by_id(
        &self,
        condition_id: domain::ConditionId,
    ) -> Result<domain::Condition, AppError> {
        let condition = self
            .condition_repo
            .get_by_id(condition_id.into())
            .await
            .map_repo_none(AppError::ConditionNotFound)?
            .into();

        Ok(condition)
    }

    /// Create a new condition.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user who is creating the condition
    /// - `description` - The description of the condition.
    ///
    /// # Returns
    /// The ID of the created condition.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_condition(
        &self,
        user: &domain::User,
        description: String,
    ) -> Result<domain::ConditionId, AppError> {
        user.require_admin()?;

        let condition = domain::CreateCondition {
            id: None,
            description,
        };
        let id = self
            .condition_repo
            .insert(condition.into())
            .await
            .map_repo_internal()?
            .into();
        Ok(id)
    }

    /// Move condition up in the sort order.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user who is moving the condition.
    /// - `condition_id` - The ID of the condition to move up.
    ///
    /// # Errors
    /// Returns an error if the condition cannot be found or if the update fails.
    pub async fn move_condition_up(
        &self,
        user: &domain::User,
        condition_id: domain::ConditionId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.condition_repo
            .move_condition_up(condition_id.into())
            .await
            .map_repo(AppError::ConditionNotFound)?;

        Ok(())
    }

    /// Move condition down in the sort order.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user who is moving the condition.
    /// - `condition_id` - The ID of the condition to move down.
    ///
    /// # Errors
    /// Returns an error if the condition cannot be found or if the update fails.
    pub async fn move_condition_down(
        &self,
        user: &domain::User,
        condition_id: domain::ConditionId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.condition_repo
            .move_condition_down(condition_id.into())
            .await
            .map_repo(AppError::ConditionNotFound)?;

        Ok(())
    }

    /// Delete a condition by its ID.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user who is deleting the condition.
    /// - `condition_id` - The ID of the condition to delete.
    ///
    /// # Errors
    /// Returns an error if the condition cannot be found or if the deletion fails.
    pub async fn delete_condition(
        &self,
        user: &domain::User,
        condition_id: domain::ConditionId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.condition_repo
            .delete(condition_id.into())
            .await
            .map_repo(AppError::ConditionNotFound)?;
        Ok(())
    }
}
