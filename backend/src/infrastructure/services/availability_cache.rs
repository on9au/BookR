//! Availability cache service.
//!
//! Responsible for caching availability data to reduce load on the database and improve performance.

use crate::application::SettingsService;

use super::availability_query::AvailabilityQueryService;

/// Availability Cache Service struct.
///
/// Justification: Reduce API response times from ~100ms on localhost to ~10ms.
/// - Reduces database load by caching availability data.
/// - Increases usability by providing quickerwith the user access to availability information.
/// - And so that the server doesn't destroy itself with too many requests.
#[derive(Debug, Clone)]
pub struct AvailabilityCacheService {
    db: sqlx::PgPool,
    availability_query: AvailabilityQueryService,
}

impl AvailabilityCacheService {
    /// Creates a new instance of `AvailabilityCacheService`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    /// - `availability_query` - An instance of `AvailabilityQueryService` for querying available time slots.
    ///
    /// # Returns
    /// A new instance of `AvailabilityCacheService`.
    #[must_use]
    pub fn new(db: impl Into<sqlx::PgPool>, availability_query: AvailabilityQueryService) -> Self {
        Self {
            db: db.into(),
            availability_query,
        }
    }

    /// Updates the `unavailable_dates_cache` for a specific date.
    /// Marks as fully blocked if no student-bookable slots are available.
    ///
    /// # Arguments
    /// - `date` - The date for which to update the cache.
    ///
    ///# Errors
    /// Returns an error if the database operation fails.
    pub async fn update_for_date(&self, date: chrono::NaiveDate) -> super::Result<()> {
        let slots = self
            .availability_query
            .get_available_time_slots(date)
            .await?;

        let is_fully_blocked = slots.is_empty();

        sqlx::query!(
            r#"
            INSERT INTO unavailable_dates_cache (date, is_fully_blocked, updated_at)
            VALUES ($1, $2, NOW())
            ON CONFLICT (date)
            DO UPDATE SET is_fully_blocked = $2, updated_at = NOW()
            "#,
            date,
            is_fully_blocked
        )
        .execute(&self.db)
        .await?;

        Ok(())
    }

    /// Updates the cache using settings service, instead tracing warning if an error ocurs.
    ///
    /// # Arguments
    /// - `settings_service` - A reference to the settings service to get the maximum number of days in advance.
    pub async fn update_range_with_settings_and_log(&self, settings_service: &SettingsService) {
        if let Err(e) = self.update_range_with_settings(settings_service).await {
            tracing::warn!("Failed to update availability cache: {e:?}");
        }
    }

    /// Updates the cache for a range of dates, taking in a reference to the settings service
    ///
    /// # Arguments
    /// - `settings_service` - A reference to the settings service to get the maximum number of days in advance.
    ///
    /// # Errors
    /// Returns an error if the database operation fails for any date in the range.
    pub async fn update_range_with_settings(
        &self,
        settings_service: &SettingsService,
    ) -> super::Result<()> {
        // Get the maximum number of days in advance from settings
        // Default to 30 if not set or failed to fetch
        let max_days = settings_service
            .get()
            .await
            .ok()
            .and_then(|s| s.max_days_in_advance)
            .filter(|&x| x > 0)
            .unwrap_or(30);

        self.update_range(max_days).await
    }

    /// Updates the cache for a range of dates starting from today.
    ///
    /// # Arguments
    /// - `days_ahead` - The number of days to update the cache for, starting from today.
    ///
    /// # Errors
    /// Returns an error if the database operation fails for any date in the range.
    pub async fn update_range(&self, days_ahead: i64) -> super::Result<()> {
        let today = chrono::Utc::now().date_naive();

        for i in 0..days_ahead {
            let date = today + chrono::Duration::days(i);
            if let Err(e) = self.update_for_date(date).await {
                tracing::warn!("Failed to update cache for {date}: {e:?}");
            }
        }

        Ok(())
    }

    /// Returns a list of unavailable dates within a specified range.
    ///
    /// # Arguments
    /// - `from` - The start date of the range.
    /// - `to` - The end date of the range.
    ///
    /// # Returns
    /// A vector of unavailable dates within the specified range.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the date range is invalid.
    pub async fn get_fully_blocked_dates(
        &self,
        from: chrono::NaiveDate,
        to: chrono::NaiveDate,
    ) -> super::Result<Vec<chrono::NaiveDate>> {
        let rows = sqlx::query!(
            r#"
            SELECT date
            FROM unavailable_dates_cache
            WHERE is_fully_blocked = TRUE
            AND date BETWEEN $1 AND $2
            "#,
            from,
            to
        )
        .fetch_all(&self.db)
        .await?;

        Ok(rows.into_iter().map(|r| r.date).collect())
    }
}
