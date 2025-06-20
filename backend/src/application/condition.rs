//! Condition Service module.

use crate::{
    domain::{self},
    error::ConditionServiceError,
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
    pub async fn get_all_conditions(
        &self,
    ) -> Result<Vec<domain::Condition>, ConditionServiceError> {
        let conditions = self.condition_repo.get_all(QueryOptions::new()).await?;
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
    ) -> Result<Option<domain::Condition>, ConditionServiceError> {
        let condition = self.condition_repo.get_by_id(condition_id.into()).await?;

        Ok(condition.map(Into::into))
    }
}
