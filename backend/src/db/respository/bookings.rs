//! Booking repository module for the backend.
//!
//! Houses database queries and interactions related to the bookings table.

use crate::db::models;

/// Booking repository struct.
///
/// This struct is responsible for interacting with the bookings table in the database.
#[derive(Debug)]
pub struct BookingsRepository<'a> {
    db: &'a sqlx::PgPool,
}

impl<'a> BookingsRepository<'a> {
    /// Creates a new instance of `BookingsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `BookingsRepository`.
    #[must_use]
    pub const fn new(db: &'a sqlx::PgPool) -> Self {
        Self { db }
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
            INSERT INTO bookings (user_id, room_id, date, time_id, status)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING booking_id
            "#,
            booking.user_id,
            booking.room_id,
            booking.date,
            booking.time_id,
            booking.status as _,
        )
        .fetch_one(self.db)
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
            INSERT INTO bookings (booking_id, user_id, room_id, date, time_id, status)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            booking_id,
            booking.user_id,
            booking.room_id,
            booking.date,
            booking.time_id,
            booking.status as _,
        )
        .execute(self.db)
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
                created_at,
                updated_at
            FROM bookings
            WHERE booking_id = $1
            "#,
            booking_id
        )
        .fetch_optional(self.db)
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
    pub async fn get_all_bookings(&self) -> anyhow::Result<Vec<models::Booking>> {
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
                created_at,
                updated_at
            FROM bookings
            "#,
        )
        .fetch_all(self.db)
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
                created_at,
                updated_at
            FROM bookings
            WHERE user_id = $1
            "#,
            user_id.as_ref()
        )
        .fetch_all(self.db)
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
                updated_at = NOW()
            WHERE booking_id = $6
            "#,
            booking.user_id,
            booking.room_id,
            booking.date,
            booking.time_id,
            booking.status as _,
            booking_id
        )
        .execute(self.db)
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
        .execute(self.db)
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
        .execute(self.db)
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
        .execute(self.db)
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
        .execute(self.db)
        .await?;

        Ok(query.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to insert a test user into the database.
    pub async fn insert_test_user(db: &sqlx::PgPool) -> String {
        let repo = crate::db::respository::UsersRepository::new(db);

        let user_id = uuid::Uuid::new_v4().to_string();

        let user = models::CreateUserBuilder::default()
            .user_id(user_id.clone())
            .name("Test User".to_string())
            .password_hash("hashed_password".to_string())
            .role(models::UserRole::Student)
            .build()
            .unwrap();

        repo.create_user(user).await.unwrap();

        user_id
    }

    /// Helper function to insert a test room into the database.
    pub async fn insert_test_room(db: &sqlx::PgPool) -> i64 {
        let repo = crate::db::respository::RoomsRepository::new(db);

        let room = models::CreateRoomBuilder::default()
            .name("Test Room".to_string())
            .build()
            .unwrap();

        repo.create_room(room).await.unwrap()
    }

    /// Helper function to insert a test time slot into the database.
    pub async fn insert_test_time_slot(db: &sqlx::PgPool) -> i64 {
        let repo = crate::db::respository::TimeSlotsRepository::new(db);

        let time_slot = models::CreateTimeSlotBuilder::default()
            .name("Test Time Slot".to_string())
            .start_time(chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap())
            .end_time(chrono::NaiveTime::from_hms_opt(10, 0, 0).unwrap())
            .student_bookable(true)
            .build()
            .unwrap();

        repo.create_time_slot(time_slot).await.unwrap()
    }

    /// Test function for creating a booking.
    #[sqlx::test]
    async fn test_create_booking(pool: sqlx::PgPool) {
        let repo = BookingsRepository::new(&pool);

        // Arrange
        let user_id = insert_test_user(&pool).await;
        let room_id = insert_test_room(&pool).await;
        let time_id = insert_test_time_slot(&pool).await;
        let date = chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();

        let booking = models::CreateBookingBuilder::default()
            .user_id(user_id.clone())
            .room_id(room_id)
            .date(date)
            .time_id(time_id)
            .status(models::BookingStatus::Pending)
            .build()
            .unwrap();

        // Act
        repo.create_booking(booking).await.unwrap();

        // Assert
        let all = repo.get_bookings_by_user_id(&user_id).await.unwrap();
        assert_eq!(all.len(), 1);
    }
}
