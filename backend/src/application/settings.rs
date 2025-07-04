//! Settings service module.
//!
//! Separation from Admin Setting service is intentional to prevent use of admin-only settings in non-admin contexts.
//!
//! This is also designed to be used by other services or controllers that need to access system settings.

use std::sync::Arc;

use crate::{domain, error::SettingsServiceError, infrastructure::repository::SettingsRepository};

/// Settings service struct.
///
/// Intended to be used by other services or controllers that need to access system settings.
#[derive(Debug, Clone)]
pub struct SettingsService {
    settings_repository: Arc<SettingsRepository>,
}

impl SettingsService {
    /// Creates a new instance of `SettingsService`.
    ///
    /// # Arguments
    /// - `settings_repository` - An instance of `SettingsRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `SettingsService`.
    pub fn new(settings_repository: impl Into<Arc<SettingsRepository>>) -> Self {
        Self {
            settings_repository: settings_repository.into(),
        }
    }

    /// Get settings.
    ///
    /// # Returns
    /// Settings object
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get(&self) -> Result<domain::SystemSettings, SettingsServiceError> {
        Ok(self.settings_repository.get().await?.into())
    }
}
