//! System Settings repository
//!
//! Houses system settings and provides methods to access and modify them.

use crate::infrastructure::models;

/// System Settings repository struct
///
/// Houses database queries and interactions related to the system settings table.
///
/// ID Is always 1, singleton entry.
#[derive(Debug, Clone)]
pub struct SettingsRepository {
    db: sqlx::PgPool,
}

impl SettingsRepository {
    /// Creates a new instance of `SettingsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// An instance of `SettingsRepository`.
    #[must_use]
    pub const fn new(db: sqlx::PgPool) -> Self {
        Self { db }
    }

    /// Get the system settings from the database.
    ///
    /// # Returns
    /// The system settings model
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the settings are not found.
    pub async fn get(&self) -> super::Result<models::SystemSettings> {
        let rec = sqlx::query_as!(
            models::SystemSettings,
            r#"
            SELECT *
            FROM system_settings
            WHERE id = 1
            "#
        )
        .fetch_one(&self.db)
        .await?;
        Ok(rec)
    }

    /// Save the system settings to the database.
    ///
    /// # Arguments
    /// - `settings` - The system settings to be saved.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the settings are not found.
    pub async fn save(&self, settings: models::SystemSettings) -> super::Result<()> {
        sqlx::query!(
            r#"
            UPDATE system_settings
            SET max_bookings_per_week = $1,
                max_bookings_per_day = $2,
                temporary_lock_minutes = $3,
                max_days_in_advance = $4,
                require_admin_approval = $5,
                updated_at = NOW()
            WHERE id = 1
            "#,
            settings.max_bookings_per_week,
            settings.max_bookings_per_day,
            settings.temporary_lock_minutes,
            settings.max_days_in_advance,
            settings.require_admin_approval
        )
        .execute(&self.db)
        .await?;
        Ok(())
    }
}
