//! Booking repository module for the backend.
//!
//! Houses database queries and interactions related to the bookings table.

use std::sync::Arc;

use crate::infrastructure::models;

use super::QueryOptions;

/// Booking repository struct.
///
/// This struct is responsible for interacting with the bookings table in the database.
#[derive(Debug)]
pub struct BookingRepository {
    db: Arc<sqlx::PgPool>,
}

impl BookingRepository {
    /// Creates a new instance of `BookingsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `BookingsRepository`.
    #[must_use]
    pub fn new(db: impl Into<Arc<sqlx::PgPool>>) -> Self {
        Self { db: db.into() }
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
    pub async fn create_booking(&self, booking: models::CreateBooking) -> anyhow::Result<i64> {
        let rec = sqlx::query!(
            r#"
            INSERT INTO bookings (user_id, room_id, date, time_id, status, details)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING booking_id
            "#,
            booking.user_id,
            booking.room_id,
            booking.date,
            booking.time_id,
            booking.status as _,
            booking.details as _,
        )
        .fetch_one(self.db.as_ref())
        .await?;

        Ok(rec.booking_id)
    }

    /// Create a new booking with a specific ID in the database.
    ///
    /// Intended for use in testing.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be created.
    /// - `booking` - A reference to the booking object to be created.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_booking_with_id(
        &self,
        booking_id: i64,
        booking: models::CreateBooking,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO bookings (booking_id, user_id, room_id, date, time_id, status, details)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            "#,
            booking_id,
            booking.user_id,
            booking.room_id,
            booking.date,
            booking.time_id,
            booking.status as _,
            booking.details as _,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(())
    }

    /// Retrieves a booking by its ID.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be retrieved.
    ///
    /// # Returns
    /// A result containing the booking if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the booking is not found.
    pub async fn get_booking_by_id(
        &self,
        booking_id: i64,
    ) -> anyhow::Result<Option<models::Booking>> {
        let booking = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                booking_id,
                user_id,
                room_id,
                date,
                time_id,
                status as "status: _",
                details as "details: _",
                created_at,
                updated_at
            FROM bookings
            WHERE booking_id = $1
            "#,
            booking_id
        )
        .fetch_optional(self.db.as_ref())
        .await?;

        Ok(booking)
    }

    /// Retrieves all bookings from the database.
    ///
    /// # Returns
    /// A result containing a vector of all bookings.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_bookings(
        &self,
        options: QueryOptions,
    ) -> anyhow::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                booking_id,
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
            options.limit,
            options.offset,
        )
        .fetch_all(self.db.as_ref())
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
    pub async fn get_bookings_by_user_id(
        &self,
        user_id: impl AsRef<str>,
    ) -> anyhow::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                booking_id,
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
            "#,
            user_id.as_ref()
        )
        .fetch_all(self.db.as_ref())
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
    pub async fn get_bookings_by_date(
        &self,
        date: chrono::NaiveDate,
    ) -> anyhow::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
            booking_id,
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
        .fetch_all(self.db.as_ref())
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
    pub async fn get_bookings_by_date_and_time(
        &self,
        date: chrono::NaiveDate,
        time_id: i64,
    ) -> anyhow::Result<Vec<models::Booking>> {
        let bookings = sqlx::query_as!(
            models::Booking,
            r#"
            SELECT 
                booking_id,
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
        .fetch_all(self.db.as_ref())
        .await?;
        Ok(bookings)
    }

    /// Updates an existing booking in the database.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be updated.
    /// - `booking` - A reference to the booking object containing the updated values.
    ///
    /// # Returns
    /// A result with a boolean indicating if the update was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn update_booking(
        &self,
        booking_id: i64,
        booking: models::UpdateBooking,
    ) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE bookings
            SET
                user_id = COALESCE($1, user_id),
                room_id = COALESCE($2, room_id),
                date = COALESCE($3, date),
                time_id = COALESCE($4, time_id),
                status = COALESCE($5, status),
                details = COALESCE($6, details),
                updated_at = NOW()
            WHERE booking_id = $7
            "#,
            booking.user_id,
            booking.room_id,
            booking.date,
            booking.time_id,
            booking.status as _,
            booking.details as _,
            booking_id
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Cancels a booking in the database.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be cancelled.
    ///
    /// # Returns
    /// A result with a boolean indicating if the cancellation was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn cancel_booking(&self, booking_id: i64) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE bookings
            SET status = $1, updated_at = NOW()
            WHERE booking_id = $2
            "#,
            models::BookingStatus::Cancelled as _,
            booking_id
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Approves a booking in the database.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be approved.
    ///
    /// # Returns
    /// A result with a boolean indicating if the approval was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn approve_booking(&self, booking_id: i64) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE bookings
            SET status = $1, updated_at = NOW()
            WHERE booking_id = $2
            "#,
            models::BookingStatus::Approved as _,
            booking_id
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Rejects a booking in the database.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be rejected.
    ///
    /// # Returns
    /// A result with a boolean indicating if the rejection was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn reject_booking(&self, booking_id: i64) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE bookings
            SET status = $1, updated_at = NOW()
            WHERE booking_id = $2
            "#,
            models::BookingStatus::Rejected as _,
            booking_id
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Deletes a booking from the database.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be deleted.
    ///
    /// # Returns
    /// A result with a boolean indicating if the deletion was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn delete_booking(&self, booking_id: i64) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            DELETE FROM bookings
            WHERE booking_id = $1
            "#,
            booking_id
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::infrastructure::{
        models::BookingDetails,
        repository::test_utils::{
            insert_test_booking, insert_test_room, insert_test_time_slot, insert_test_user,
        },
    };

    use super::*;

    /// Test for creating a booking and fetching it by all bookings.
    #[sqlx::test]
    async fn test_create_get_booking(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        insert_test_booking(pool).await;

        // Assert
        let all = repo.get_all_bookings(QueryOptions::new()).await.unwrap();
        assert_eq!(all.len(), 1);
    }

    /// Test for getting a booking by user ID.
    #[sqlx::test]
    async fn test_get_booking_by_user_id(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        // Arrange
        let user_id = insert_test_user(pool.clone()).await;
        let room_id = insert_test_room(pool.clone()).await;
        let time_id = insert_test_time_slot(pool).await;

        let booking = models::CreateBookingBuilder::default()
            .user_id(user_id.clone())
            .room_id(room_id)
            .date(chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap())
            .time_id(time_id)
            .status(models::BookingStatus::Pending)
            .details(BookingDetails::Student {
                purpose: "Test booking".to_string(),
                attendees: "Test attendee".to_string(),
                requirements: "Test requirements".to_string(),
            })
            .build()
            .unwrap();

        repo.create_booking(booking).await.unwrap();

        // Act
        let result = repo.get_bookings_by_user_id(user_id).await.unwrap();
        assert_eq!(result.len(), 1);
    }

    /// Test for getting a booking by ID.
    #[sqlx::test]
    async fn test_get_booking_by_id(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        // Arrange
        let user_id = insert_test_user(pool.clone()).await;
        let room_id = insert_test_room(pool.clone()).await;
        let time_id = insert_test_time_slot(pool).await;
        let date = chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();

        let booking = models::CreateBookingBuilder::default()
            .user_id(user_id.clone())
            .room_id(room_id)
            .date(date)
            .time_id(time_id)
            .status(models::BookingStatus::Pending)
            .details(BookingDetails::Student {
                purpose: "Test booking".to_string(),
                attendees: "Test attendee".to_string(),
                requirements: "Test requirements".to_string(),
            })
            .build()
            .unwrap();

        let booking_id = repo.create_booking(booking).await.unwrap();

        // Act
        let result = repo.get_booking_by_id(booking_id).await.unwrap();

        // Assert
        assert!(result.is_some());
        let booking = result.unwrap();
        assert_eq!(booking.user_id, user_id);
        assert_eq!(booking.room_id, room_id);
        assert_eq!(booking.date, date);
        assert_eq!(booking.time_id, time_id);
        assert_eq!(booking.status, models::BookingStatus::Pending);
    }

    /// Test for updating a booking.
    #[sqlx::test]
    async fn test_update_booking(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        let booking_id = insert_test_booking(pool).await;

        // Act
        let updated_booking = models::UpdateBookingBuilder::default()
            .date(chrono::NaiveDate::from_ymd_opt(2025, 1, 2).unwrap())
            .status(models::BookingStatus::Approved)
            .build()
            .unwrap();

        repo.update_booking(booking_id, updated_booking)
            .await
            .unwrap();

        // Assert
        let result = repo.get_booking_by_id(booking_id).await.unwrap().unwrap();

        assert_eq!(
            result.date,
            chrono::NaiveDate::from_ymd_opt(2025, 1, 2).unwrap()
        );

        assert_eq!(result.status, models::BookingStatus::Approved);
    }

    /// Test for deleting a booking.
    #[sqlx::test]
    async fn test_delete_booking(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        let booking_id = insert_test_booking(pool).await;

        // Act
        repo.delete_booking(booking_id).await.unwrap();

        // Assert
        let result = repo.get_booking_by_id(booking_id).await.unwrap();
        assert!(result.is_none());
    }

    /// Test for cancelling a booking.
    #[sqlx::test]
    async fn test_cancel_booking(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        let booking_id = insert_test_booking(pool).await;

        // Act
        repo.cancel_booking(booking_id).await.unwrap();

        // Assert
        let result = repo.get_booking_by_id(booking_id).await.unwrap().unwrap();
        assert_eq!(result.status, models::BookingStatus::Cancelled);
    }

    /// Test for approving a booking.
    #[sqlx::test]
    async fn test_approve_booking(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        let booking_id = insert_test_booking(pool).await;

        // Act
        repo.approve_booking(booking_id).await.unwrap();

        // Assert
        let result = repo.get_booking_by_id(booking_id).await.unwrap().unwrap();
        assert_eq!(result.status, models::BookingStatus::Approved);
    }

    /// Test for rejecting a booking.
    #[sqlx::test]
    async fn test_reject_booking(pool: sqlx::PgPool) {
        let pool = Arc::new(pool);

        let repo = BookingRepository::new(pool.clone());

        let booking_id = insert_test_booking(pool).await;

        // Act
        repo.reject_booking(booking_id).await.unwrap();

        // Assert
        let result = repo.get_booking_by_id(booking_id).await.unwrap().unwrap();
        assert_eq!(result.status, models::BookingStatus::Rejected);
    }
}
