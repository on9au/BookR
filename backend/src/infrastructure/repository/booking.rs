//! Booking repository module for the backend.
//!
//! Houses database queries and interactions related to the bookings table.

#![allow(clippy::cast_possible_wrap)]

use crate::{
    domain::{OffsetLimit, OffsetPage},
    error::RepositoryError,
    infrastructure::{
        models::{self, AdminBookingFilters, BookingSortKey, SortDir},
        services::availability_cache::AvailabilityCacheService,
    },
};

use super::QueryOptions;

/// Booking repository struct.
///
/// This struct is responsible for interacting with the bookings table in the database.
#[derive(Debug, Clone)]
pub struct BookingRepository {
    db: sqlx::PgPool,
    availability_cache: AvailabilityCacheService,
}

impl BookingRepository {
    /// Creates a new instance of `BookingsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    /// - `availability_cache` - An instance of `AvailabilityCacheService` for managing availability cache.
    ///
    /// # Returns
    /// A new instance of `BookingsRepository`.
    #[must_use]
    pub fn new(db: impl Into<sqlx::PgPool>, availability_cache: AvailabilityCacheService) -> Self {
        Self {
            db: db.into(),
            availability_cache,
        }
    }

    /// Creates a new booking in the database.
    ///
    /// # Arguments
    /// - `booking` - A reference to the booking object to be created.
    ///
    /// # Returns
    /// A result with the booking ID if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn insert(&self, booking: models::CreateBooking) -> super::Result<i64> {
        if let Some(id) = booking.id {
            // Explicit id provided: enforce uniqueness
            let rec = sqlx::query!(
                r#"
            INSERT INTO bookings (id, user_id, room_id, date, time_id, status, details)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
                id,
                booking.user_id,
                booking.room_id,
                booking.date,
                booking.time_id,
                booking.status as _,
                booking.details as _,
            )
            .fetch_one(&self.db)
            .await?;

            self.availability_cache
                .update_for_date(booking.date)
                .await?;

            Ok(rec.id)
        } else {
            // No id provided: let DB auto-generate
            let rec = sqlx::query!(
                r#"
            INSERT INTO bookings (user_id, room_id, date, time_id, status, details)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id
            "#,
                booking.user_id,
                booking.room_id,
                booking.date,
                booking.time_id,
                booking.status as _,
                booking.details as _,
            )
            .fetch_one(&self.db)
            .await?;

            self.availability_cache
                .update_for_date(booking.date)
                .await?;

            Ok(rec.id)
        }
    }

    /// Retrieves a booking by its ID.
    ///
    /// # Arguments
    /// - `id` - The ID of the booking to be retrieved.
    ///
    /// # Returns
    /// A result containing the booking if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the booking is not found.
    pub async fn get_by_id(&self, id: i64) -> super::Result<Option<models::Booking>> {
        let booking = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                id,
                user_id,
                room_id,
                date,
                time_id,
                status as "status: _",
                details as "details: _",
                created_at,
                updated_at
            FROM bookings
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.db)
        .await?;

        Ok(booking)
    }

    /// Retrieves bookings based on provided filters, sorting, and pagination.
    ///
    /// # Arguments
    /// - `filters` - The filters to apply to the query.
    /// - `sort_key` - The key to sort the results by.
    /// - `dir` - The direction to sort the results (ascending or descending).
    /// - `page` - The pagination parameters (offset and limit).
    /// - `with_count` - Whether to include the total count of matching records.
    ///
    /// # Returns
    /// A result containing a paginated list of bookings.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::cast_sign_loss)]
    #[allow(clippy::too_many_lines)]
    pub async fn get_by_offset_filter(
        &self,
        filters: AdminBookingFilters,
        sort_key: BookingSortKey,
        dir: SortDir,
        page: OffsetLimit,
        with_count: bool,
    ) -> Result<OffsetPage<models::Booking>, RepositoryError> {
        let (offset, limit) = page.clamped();

        // Whitelist ORDER BY (stable with tiebreakers)
        let order_sql = match (sort_key, dir) {
            (BookingSortKey::CreatedAt, SortDir::Desc) => "created_at DESC, id DESC",
            (BookingSortKey::CreatedAt, SortDir::Asc) => "created_at ASC, id ASC",
            (BookingSortKey::UpdatedAt, SortDir::Desc) => "updated_at DESC, id DESC",
            (BookingSortKey::UpdatedAt, SortDir::Asc) => "updated_at ASC, id ASC",
            (BookingSortKey::Date, SortDir::Desc) => "date DESC, time_id DESC, id DESC",
            (BookingSortKey::Date, SortDir::Asc) => "date ASC, time_id ASC, id ASC",
            (BookingSortKey::TimeId, SortDir::Desc) => "time_id DESC, date DESC, id DESC",
            (BookingSortKey::TimeId, SortDir::Asc) => "time_id ASC, date ASC, id ASC",
            (BookingSortKey::UserId, SortDir::Desc) => {
                "user_id DESC, date DESC, time_id DESC, id DESC"
            }
            (BookingSortKey::UserId, SortDir::Asc) => {
                "user_id ASC, date DESC, time_id DESC, id DESC"
            }
            (BookingSortKey::RoomId, SortDir::Desc) => {
                "room_id DESC, date DESC, time_id DESC, id DESC"
            }
            (BookingSortKey::RoomId, SortDir::Asc) => {
                "room_id ASC, date DESC, time_id DESC, id DESC"
            }
            (BookingSortKey::Status, SortDir::Desc) => {
                "status DESC, date DESC, time_id DESC, id DESC"
            }
            (BookingSortKey::Status, SortDir::Asc) => {
                "status ASC, date DESC, time_id DESC, id DESC"
            }
        };

        // NOTE:
        // - details_text_contains is matched against the JSONB text; consider a GIN index on details for performance.
        // - All optional predicates are kept in a single statement via "IS NULL OR ..."
        let items: Vec<models::Booking> = sqlx::query_as::<_, models::Booking>(&format!(
            r#"
        SELECT
            id,
            user_id,
            room_id,
            date,
            time_id,
            status        AS "status: _",
            details       AS "details: _",
            created_at,
            updated_at
        FROM bookings
        WHERE ($1::text      IS NULL OR user_id = $1)
          AND ($2::bigint    IS NULL OR room_id = $2)
          AND ($3::date      IS NULL OR date >= $3)
          AND ($4::date      IS NULL OR date <  $4)
          AND ($5::timestamptz IS NULL OR created_at >= $5)
          AND ($6::timestamptz IS NULL OR created_at <  $6)
          AND ($7::timestamptz IS NULL OR updated_at >= $7)
          AND ($8::timestamptz IS NULL OR updated_at <  $8)
          AND ($9::text      IS NULL OR status = $9::booking_status)
          AND ($10::text     IS NULL OR details::text ILIKE ('%' || $10 || '%'))
          AND ($11::bigint   IS NULL OR time_id = $11)
        ORDER BY {order_sql}
        LIMIT $11 OFFSET $12
        "#
        ))
        .bind(filters.user_id.clone())
        .bind(filters.room_id)
        .bind(filters.date_from)
        .bind(filters.date_to)
        .bind(filters.created_from)
        .bind(filters.created_to)
        .bind(filters.updated_from)
        .bind(filters.updated_to)
        .bind(filters.status) // or cast directly if you mapped a pg enum
        .bind(filters.details_text_contains.clone())
        .bind(filters.time_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db)
        .await
        .map_err(RepositoryError::from)?;

        let total = if with_count {
            let cnt: i64 = sqlx::query_scalar(
                r"
            SELECT COUNT(*)
            FROM bookings
            WHERE ($1::text      IS NULL OR user_id = $1)
              AND ($2::bigint    IS NULL OR room_id = $2)
              AND ($3::date      IS NULL OR date >= $3)
              AND ($4::date      IS NULL OR date <  $4)
              AND ($5::timestamptz IS NULL OR created_at >= $5)
              AND ($6::timestamptz IS NULL OR created_at <  $6)
              AND ($7::timestamptz IS NULL OR updated_at >= $7)
              AND ($8::timestamptz IS NULL OR updated_at <  $8)
              AND ($9::text      IS NULL OR status = $9::booking_status)
              AND ($10::text     IS NULL OR details::text ILIKE ('%' || $10 || '%'))
              AND ($11::bigint   IS NULL OR time_id = $11)
            ",
            )
            .bind(filters.user_id)
            .bind(filters.room_id)
            .bind(filters.date_from)
            .bind(filters.date_to)
            .bind(filters.created_from)
            .bind(filters.created_to)
            .bind(filters.updated_from)
            .bind(filters.updated_to)
            .bind(filters.status)
            .bind(filters.details_text_contains)
            .bind(filters.time_id)
            .fetch_one(&self.db)
            .await
            .map_err(RepositoryError::from)?;
            cnt as u64
        } else {
            0
        };

        Ok(OffsetPage {
            items,
            total,
            offset: offset as u64,
            limit: limit as u64,
        })
    }

    /// Retrieves all bookings from the database.
    ///
    /// # Returns
    /// A result containing a vector of all bookings.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all(&self, options: QueryOptions) -> super::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                id,
                user_id,
                room_id,
                date,
                time_id,
                status as "status: _",
                details as "details: _",
                created_at,
                updated_at
            FROM bookings
            LIMIT $1 OFFSET $2
            "#,
            options.limit.map(|l| l as i64),
            options.offset.map_or(0, |l| l as i64),
        )
        .fetch_all(&self.db)
        .await?;

        Ok(bookings)
    }

    /// Retrieves all bookings for a specific user.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user whose bookings are to be retrieved.
    ///
    /// # Returns
    /// A result containing a vector of bookings for the specified user.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_by_user_id(
        &self,
        user_id: impl AsRef<str>,
        options: QueryOptions,
    ) -> super::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                id,
                user_id,
                room_id,
                date,
                time_id,
                status as "status: _",
                details as "details: _",
                created_at,
                updated_at
            FROM bookings
            WHERE user_id = $1
            ORDER BY date DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id.as_ref(),
            options.limit.map(|l| l as i64),
            options.offset.map(|l| l as i64),
        )
        .fetch_all(&self.db)
        .await?;

        Ok(bookings)
    }

    /// Get all bookings on a specific date.
    ///
    /// # Arguments
    /// - `date` - The date to get all the bookings.
    ///
    /// # Returns
    /// - A result containing a vector of bookings on the specific date.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_by_date(
        &self,
        date: chrono::NaiveDate,
    ) -> super::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
            id,
            user_id,
            room_id,
            date,
            time_id,
            status as "status: _",
            details as "details: _",
            created_at,
            updated_at
            FROM bookings
            WHERE date = $1
            "#,
            date
        )
        .fetch_all(&self.db)
        .await?;
        Ok(bookings)
    }

    /// Get all bookings on a specific date and time slot.
    ///
    /// # Arguments
    /// - `date` - The date to get all the bookings.
    /// - `time_id` - The ID of the time slot to get all the bookings.
    ///
    /// # Returns
    /// A result containing a vector of bookings on the specific date and time slot.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_by_date_and_time(
        &self,
        date: chrono::NaiveDate,
        time_id: i64,
    ) -> super::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                id,
                user_id,
                room_id,
                date,
                time_id,
                status as "status: _",
                details as "details: _",
                created_at,
                updated_at
            FROM bookings
            WHERE date = $1 AND time_id = $2
            "#,
            date,
            time_id
        )
        .fetch_all(&self.db)
        .await?;
        Ok(bookings)
    }

    /// Get all bookings on a specific date, time, and room.
    ///
    /// # Arguments
    /// - `date` - The date to get all the bookings.
    /// - `time_id` - The ID of the time slot to get all the bookings.
    /// - `room_id` - The ID of the room to get all the bookings.
    ///
    /// # Returns
    /// A result containing a vector of bookings on the specific date, time slot, and room.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_by_date_time_and_room(
        &self,
        date: chrono::NaiveDate,
        time_id: i64,
        room_id: i64,
    ) -> super::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                id,
                user_id,
                room_id,
                date,
                time_id,
                status as "status: _",
                details as "details: _",
                created_at,
                updated_at
            FROM bookings
            WHERE date = $1 AND time_id = $2 AND room_id = $3
            "#,
            date,
            time_id,
            room_id
        )
        .fetch_all(&self.db)
        .await?;
        Ok(bookings)
    }

    /// Get count of active bookings in a week's time
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user to check for active bookings.
    /// - `date` - The date to check for active bookings.
    ///
    /// # Returns
    /// Number of active bookings in a week's time
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_active_bookings_count_in_same_week(
        &self,
        user_id: impl AsRef<str>,
        date: chrono::NaiveDate,
    ) -> super::Result<i64> {
        let count = sqlx::query!(
            r#"
            SELECT COUNT(*) FROM bookings
            WHERE user_id = $1
            AND status IN ('pending', 'approved')
            AND date >= date_trunc('week', $2::DATE)
            AND date < date_trunc('week', $2::DATE) + INTERVAL '1 week';
            "#,
            user_id.as_ref(),
            date
        )
        .fetch_one(&self.db)
        .await?;
        Ok(count.count.unwrap_or(0))
    }

    /// Get count of active bookings in a specific date
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user to check for active bookings.
    /// - `date` - The date to check for active bookings.
    ///
    /// # Returns
    /// Number of active bookings in a specific date
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_active_bookings_count_in_date(
        &self,
        user_id: impl AsRef<str>,
        date: chrono::NaiveDate,
    ) -> super::Result<i64> {
        let count = sqlx::query!(
            r#"
            SELECT COUNT(*) FROM bookings
            WHERE user_id = $1
            AND status IN ('pending', 'approved')
            AND date = $2;
            "#,
            user_id.as_ref(),
            date
        )
        .fetch_one(&self.db)
        .await?;
        Ok(count.count.unwrap_or(0))
    }

    /// Save a booking to the database.
    ///
    /// # Arguments
    /// - `booking` - The booking object to be saved.
    ///
    /// # Returns
    /// ID of the saved booking if successful.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn save(&self, booking: models::Booking) -> super::Result<i64> {
        let query = sqlx::query!(
            r#"
            UPDATE bookings
            SET user_id = $1,
                room_id = $2,
                date = $3,
                time_id = $4,
                status = $5,
                details = $6,
                updated_at = NOW()
            WHERE id = $7
            RETURNING id
            "#,
            booking.user_id,
            booking.room_id,
            booking.date,
            booking.time_id,
            booking.status as _,
            booking.details as _,
            booking.id,
        )
        .fetch_optional(&self.db)
        .await?;

        self.availability_cache
            .update_for_date(booking.date)
            .await?;

        query.map_or_else(|| Err(RepositoryError::NotFound), |rec| Ok(rec.id))
    }

    /// Deletes a booking from the database.
    ///
    /// # Arguments
    /// - `id` - The ID of the booking to be deleted.
    ///
    /// # Errors
    /// Returns an error if not found or the database operation fails.
    pub async fn delete(&self, id: i64) -> super::Result<()> {
        let query = sqlx::query!(
            r#"
            DELETE FROM bookings
            WHERE id = $1
            RETURNING date
            "#,
            id
        )
        .fetch_optional(&self.db)
        .await?;

        if let Some(rec) = query {
            self.availability_cache.update_for_date(rec.date).await?;
        } else {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}
