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

    /// Initialize the system settings in the database if it does not exist.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn initialize(&self) -> super::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO system_settings (max_bookings_per_week, max_bookings_per_day, temporary_lock_minutes, require_admin_approval)
            VALUES (10, 5, 15, false)
            ON CONFLICT DO NOTHING
            "#
        )
        .execute(&self.db)
        .await?;
        Ok(())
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
            SELECT id, max_bookings_per_week, max_bookings_per_day, temporary_lock_minutes, require_admin_approval, created_at, updated_at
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
                require_admin_approval = $4,
                updated_at = NOW()
            WHERE id = 1
            "#,
            settings.max_bookings_per_week,
            settings.max_bookings_per_day,
            settings.temporary_lock_minutes,
            settings.require_admin_approval
        )
        .execute(&self.db)
        .await?;
        Ok(())
    }
}
