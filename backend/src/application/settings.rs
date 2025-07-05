//! Settings service module.
//!
//! Separation from Admin Setting service is intentional to prevent use of admin-only settings in non-admin contexts.
//!
//! This is also designed to be used by other services or controllers that need to access system settings.

use std::sync::Arc;

use crate::{
    domain,
    error::{AppError, RepoInternalExt, RepoResultExt},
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

    /// Initialize the system settings in the database if it does not exist.
    ///
    /// Admin only
    ///
    /// # Arguments
    /// - `user` - The user who is initializing the settings.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn initialize(&self, user: &domain::User) -> Result<(), AppError> {
        user.require_admin()?;

        self.settings_repo.initialize().await.map_repo_internal()?;

        Ok(())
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
