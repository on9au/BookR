//! Booking service module.
use std::sync::Arc;

use crate::{
    domain,
    error::BookingServiceError,
    infrastructure::repository::{BookingRepository, TemporaryLockRepository},
};

/// Booking service struct.
#[derive(Debug)]
pub struct BookingService {
    booking_repo: Arc<BookingRepository>,
    temporary_lock_repo: Arc<TemporaryLockRepository>,
}

impl BookingService {
    /// Creates a new instance of `BookingService`.
    ///
    /// # Arguments
    /// - `booking_repo`: An instance of `BookingRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `BookingService`.
    pub fn new(
        booking_repo: impl Into<Arc<BookingRepository>>,
        temporary_lock_repo: impl Into<Arc<TemporaryLockRepository>>,
    ) -> Self {
        Self {
            booking_repo: booking_repo.into(),
            temporary_lock_repo: temporary_lock_repo.into(),
        }
    }

    /// Gets user's bookings by their `UserId`.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user whose booking is to be retrieved.
    ///
    /// # Returns
    /// A vec of bookings associated with the user.
    ///
    /// # Errors
    /// Returns an error if the database method fails.
    pub async fn get_user_bookings(
        &self,
        user_id: domain::UserId,
    ) -> Result<Vec<domain::Booking>, BookingServiceError> {
        Ok(self
            .booking_repo
            .get_all_by_user_id(user_id.as_str())
            .await?
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>())
    }

    /// Create a new booking from a temporary lock.
    ///
    /// # Arguments
    /// - `lock_id` - The ID of the temporary lock to be used for creating the booking.
    /// - `details` - Student booking details.
    ///
    /// # Returns
    /// A result containing the created booking.
    ///
    /// # Errors
    /// Returns an error if the booking creation fails, such as if the lock has expired or if the database operation fails.
    pub async fn create_booking_from_lock(
        &self,
        lock_id: domain::LockId,
        details: domain::BookingDetailsStudent,
    ) -> Result<domain::BookingId, BookingServiceError> {
        let lock: domain::TemporaryLock = self
            .temporary_lock_repo
            .get_by_id(lock_id.into())
            .await?
            .ok_or_else(|| BookingServiceError::TemporaryLockNotFound(lock_id))?
            .into();

        let create_booking = lock.into_booking(details);

        Ok(self
            .booking_repo
            .insert(create_booking.into())
            .await?
            .into())
    }

    // /// Cancel a booking by its ID.
    // ///
    // /// # Arguments
    // /// - `booking_id` - The ID of the booking to be canceled.
    // ///
}
