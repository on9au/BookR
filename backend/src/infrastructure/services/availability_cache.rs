//! Availability cache service.
//!
//! Responsible for caching availability data to reduce load on the database and improve performance.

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
