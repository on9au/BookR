//! Condition Admin Service module.

use crate::{
    domain::{self, ConditionId},
    error::AdminServiceError,
    infrastructure::repository::ConditionRepository,
};
use std::sync::Arc;

/// Condition Admin Service struct.
#[derive(Debug, Clone)]
pub struct ConditionAdminService {
    condition_repo: Arc<ConditionRepository>,
}

impl ConditionAdminService {
    /// Creates a new instance of `ConditionAdminService`.
    ///
    /// # Arguments
    /// - `condition_repo` - An instance of `ConditionRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `ConditionAdminService`.
    pub fn new(condition_repo: impl Into<Arc<ConditionRepository>>) -> Self {
        Self {
            condition_repo: condition_repo.into(),
        }
    }

    /// Create a new condition.
    ///
    /// # Arguments
    /// - `description` - The description of the condition.
    ///
    /// # Returns
    /// The ID of the created condition.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_condition(
        &self,
        description: String,
    ) -> Result<ConditionId, AdminServiceError> {
        let condition = domain::CreateCondition {
            id: None,
            description,
        };
        let id = self.condition_repo.insert(condition.into()).await?.into();
        Ok(id)
    }

    /// Move condition up in the sort order.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to move up.
    ///
    /// # Errors
    /// Returns an error if the condition cannot be found or if the update fails.
    pub async fn move_condition_up(
        &self,
        condition_id: ConditionId,
    ) -> Result<(), AdminServiceError> {
        self.condition_repo
            .move_condition_up(condition_id.into())
            .await?;
        Ok(())
    }

    /// Move condition down in the sort order.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to move down.
    ///
    /// # Errors
    /// Returns an error if the condition cannot be found or if the update fails.
    pub async fn move_condition_down(
        &self,
        condition_id: ConditionId,
    ) -> Result<(), AdminServiceError> {
        self.condition_repo
            .move_condition_down(condition_id.into())
            .await?;
        Ok(())
    }

    /// Delete a condition by its ID.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to delete.
    ///
    /// # Errors
    /// Returns an error if the condition cannot be found or if the deletion fails.
    pub async fn delete_condition(
        &self,
        condition_id: ConditionId,
    ) -> Result<(), AdminServiceError> {
        self.condition_repo.delete(condition_id.into()).await?;
        Ok(())
    }
}
