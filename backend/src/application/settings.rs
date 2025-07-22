//! Settings service module.
//!
//! Separation from Admin Setting service is intentional to prevent use of admin-only settings in non-admin contexts.
//!
//! This is also designed to be used by other services or controllers that need to access system settings.

use std::sync::Arc;

use crate::{
    domain,
    error::{AppError, RepoResultExt},
    infrastructure::repository::SettingsRepository,
};

/// Settings service struct.
///
/// Intended to be used by other services or controllers that need to access system settings.
#[derive(Debug, Clone)]
pub struct SettingsService {
    settings_repo: Arc<SettingsRepository>,
}

impl SettingsService {
    /// Creates a new instance of `SettingsService`.
    ///
    /// # Arguments
    /// - `settings_repo` - An instance of `SettingsRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `SettingsService`.
    pub fn new(settings_repo: impl Into<Arc<SettingsRepository>>) -> Self {
        Self {
            settings_repo: settings_repo.into(),
        }
    }

    /// Get settings.
    ///
    /// # Returns
    /// Settings object
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get(&self) -> Result<domain::SystemSettings, AppError> {
        Ok(self
            .settings_repo
            .get()
            .await
            .map_repo(AppError::SettingsNotFound)?
            .into())
    }

    /// Update the system settings in the database.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user who is updating the settings. Must be an admin.
    /// - `edit_settings_command` - The command containing the new settings values.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the settings are invalid.
    pub async fn update(
        &self,
        user: &domain::User,
        edit_settings_command: domain::ModifySettingsCommand,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.settings_repo
            .save(edit_settings_command.into())
            .await
            .map_repo(AppError::SettingsNotFound)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, OnceLock};

    use crate::{
        application::SettingsService,
        domain::{self, ModifySettingsCommand, User, UserId, UserRole},
        error::AppError,
        infrastructure::repository::SettingsRepository,
    };
    use sqlx::PgPool;

    fn make_admin_user() -> User {
        User {
            id: UserId::from("ADMIN"),
            name: "Admin".to_string(),
            role: UserRole::Admin,
            password_hash: "dummy".into(),
            session_hash: OnceLock::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    fn make_student_user() -> User {
        User {
            id: UserId::from("STUDENT"),
            name: "Student".to_string(),
            role: UserRole::Student,
            password_hash: "dummy".into(),
            session_hash: OnceLock::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    fn make_service(pool: PgPool) -> SettingsService {
        let repo = Arc::new(SettingsRepository::new(pool));
        SettingsService::new(repo)
    }

    #[sqlx::test]
    async fn admin_can_update_settings(pool: PgPool) {
        let service = make_service(pool);
        let admin = make_admin_user();

        let cmd = domain::ModifySettingsCommand {
            max_days_in_advance: Some(5),
            require_admin_approval: true,
            max_bookings_per_week: Some(10),
            max_bookings_per_day: Some(3),
            temporary_lock_minutes: 20,
        };

        service.update(&admin, cmd).await.unwrap();

        let updated = service.get().await.unwrap();
        assert_eq!(updated.max_days_in_advance, Some(5));
        assert!(updated.require_admin_approval);
        assert_eq!(updated.max_bookings_per_week, Some(10));
        assert_eq!(updated.max_bookings_per_day, Some(3));
        assert_eq!(updated.temporary_lock_minutes, 20);
    }

    #[sqlx::test]
    async fn non_admin_cannot_update_settings(pool: PgPool) {
        let service = make_service(pool);
        let student = make_student_user();

        let cmd = ModifySettingsCommand {
            max_days_in_advance: Some(999),
            require_admin_approval: false,
            max_bookings_per_week: Some(10),
            max_bookings_per_day: Some(3),
            temporary_lock_minutes: 20,
        };

        let result = service.update(&student, cmd).await;
        assert!(matches!(result, Err(AppError::Forbidden)));
    }
}
