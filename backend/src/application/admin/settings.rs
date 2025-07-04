//! Settings Admin Service module.

use std::sync::Arc;

use crate::{domain, error::AdminServiceError, infrastructure::repository::SettingsRepository};

/// Settings Admin Service struct.
#[derive(Debug, Clone)]
pub struct SettingsAdminService {
    time_slot_repo: Arc<SettingsRepository>,
}

impl SettingsAdminService {
    /// Creates a new instance of `SettingsAdminService`.
    ///
    /// # Arguments
    /// - `settings_repo` - An instance of `SettingsRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `SettingsAdminService`.
    pub fn new(settings_repo: impl Into<Arc<SettingsRepository>>) -> Self {
        Self {
            time_slot_repo: settings_repo.into(),
        }
    }

    /// Initialize the system settings in the database if it does not exist.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn initialize(&self) -> Result<(), AdminServiceError> {
        self.time_slot_repo.initialize().await?;

        Ok(())
    }

    /// Get the system settings from the database.
    ///
    /// # Returns
    /// The system settings entity
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the settings are not found.
    pub async fn get(&self) -> Result<domain::SystemSettings, AdminServiceError> {
        let settings = self.time_slot_repo.get().await?;
        Ok(settings.into())
    }

    /// Update the system settings in the database.
    ///
    /// # Arguments
    /// - `edit_settings_command` - The command containing the new settings values.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the settings are invalid.
    pub async fn update(
        &self,
        edit_settings_command: domain::ModifySettingsCommand,
    ) -> Result<(), AdminServiceError> {
        self.time_slot_repo
            .save(edit_settings_command.into())
            .await?;

        Ok(())
    }
}
