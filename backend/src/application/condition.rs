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

#[cfg(test)]
mod tests {
    use crate::{
        application::ConditionService,
        domain::{ConditionId, User, UserId, UserRole},
        infrastructure::repository::ConditionRepository,
    };
    use sqlx::PgPool;
    use std::sync::{Arc, OnceLock};

    /// Helper function to create a new instance of `ConditionService` with a given database pool.
    fn make_service(pool: PgPool) -> ConditionService {
        let repo = Arc::new(ConditionRepository::new(pool));
        ConditionService::new(repo)
    }

    /// Helper function to create a dummy admin user.
    fn make_admin_user() -> User {
        User {
            id: UserId::from("ADMIN1"),
            name: "Admin User".to_string(),
            password_hash: "dummy_hash".into(),
            role: UserRole::Admin,
            session_hash: OnceLock::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    /// Helper function to create a dummy student user.
    fn make_student_user() -> User {
        User {
            id: UserId::from("USER1"),
            name: "Student User".to_string(),
            password_hash: "dummy_hash".into(),
            role: UserRole::Student,
            session_hash: OnceLock::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[sqlx::test]
    async fn create_and_get_condition(pool: PgPool) {
        let service = make_service(pool);
        let admin = make_admin_user();

        let description = "Must not eat the piano".to_string();
        let id = service
            .create_condition(&admin, description.clone())
            .await
            .unwrap();

        let fetched = service.get_condition_by_id(id).await.unwrap();
        assert_eq!(fetched.description, description);
    }

    #[sqlx::test]
    async fn create_condition_fails_for_non_admin(pool: PgPool) {
        let service = make_service(pool);
        let student = make_student_user();

        let result = service
            .create_condition(&student, "No screaming".into())
            .await;
        assert!(matches!(result, Err(crate::error::AppError::Forbidden)));
    }

    #[sqlx::test]
    async fn get_all_conditions_returns_ordered(pool: PgPool) {
        let service = make_service(pool.clone());
        let admin = make_admin_user();

        let _ = service
            .create_condition(&admin, "Cond A".into())
            .await
            .unwrap();
        let _ = service
            .create_condition(&admin, "Cond B".into())
            .await
            .unwrap();

        let all = service.get_all_conditions().await.unwrap();
        assert!(all.len() >= 2);
        assert!(all[0].sort_order <= all[1].sort_order);
    }

    #[sqlx::test]
    async fn move_condition_up_and_down(pool: PgPool) {
        let service = make_service(pool);
        let admin = make_admin_user();

        let id1 = service.create_condition(&admin, "C1".into()).await.unwrap();
        let id2 = service.create_condition(&admin, "C2".into()).await.unwrap();

        // Move second up, should swap with first
        service.move_condition_up(&admin, id2).await.unwrap();

        let all = service.get_all_conditions().await.unwrap();
        let ids: Vec<ConditionId> = all.into_iter().map(|c| c.id).collect();
        assert_eq!(ids, vec![id2, id1]);

        // Move it back down
        service.move_condition_down(&admin, id2).await.unwrap();
        let all = service.get_all_conditions().await.unwrap();
        let ids: Vec<ConditionId> = all.into_iter().map(|c| c.id).collect();
        assert_eq!(ids, vec![id1, id2]);
    }

    #[sqlx::test]
    async fn delete_condition_works(pool: PgPool) {
        let service = make_service(pool);
        let admin = make_admin_user();

        let id = service
            .create_condition(&admin, "Delete me".into())
            .await
            .unwrap();
        service.delete_condition(&admin, id).await.unwrap();

        let result = service.get_condition_by_id(id).await;
        assert!(matches!(
            result,
            Err(crate::error::AppError::ConditionNotFound)
        ));
    }
}
