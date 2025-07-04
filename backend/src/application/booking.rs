//! Booking service module.

use std::sync::Arc;

use crate::{
    domain,
    error::BookingServiceError,
    infrastructure::repository::{BookingRepository, TemporaryLockRepository},
};

use super::SettingsService;

/// Booking service struct.
#[derive(Debug, Clone)]
pub struct BookingService {
    booking_repo: Arc<BookingRepository>,
    temporary_lock_repo: Arc<TemporaryLockRepository>,
    settings_service: SettingsService,
}

impl BookingService {
    /// Creates a new instance of `BookingService`.
    ///
    /// # Arguments
    /// - `booking_repo` - An instance of `BookingRepository` wrapped in an `Arc`.
    /// - `temporary_lock_repo` - An instance of `TemporaryLockRepository` wrapped in an `Arc`.
    /// - `settings_service` - An instance of `SettingsService` for accessing application settings.
    ///
    /// # Returns
    /// An instance of `BookingService`.
    pub fn new(
        booking_repo: impl Into<Arc<BookingRepository>>,
        temporary_lock_repo: impl Into<Arc<TemporaryLockRepository>>,
        settings_service: SettingsService,
    ) -> Self {
        Self {
            booking_repo: booking_repo.into(),
            temporary_lock_repo: temporary_lock_repo.into(),
            settings_service,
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

    /// Get a booking by its ID.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user who is retrieving the booking.
    /// - `booking_id` - The ID of the booking to be retrieved.
    ///
    /// # Returns
    /// The booking with the specified ID, if it exists.
    ///
    /// # Errors
    /// Returns an error if the user does not own the booking, or if the database operation fails.
    pub async fn get_booking_by_id(
        &self,
        user_id: domain::UserId,
        booking_id: domain::BookingId,
    ) -> Result<Option<domain::Booking>, BookingServiceError> {
        let booking: Option<domain::Booking> = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .map(Into::into);

        // Check if the booking belongs to the user if it exists.
        if let Some(ref booking) = booking {
            if booking.user_id != user_id {
                return Err(BookingServiceError::BookingUnauthorized(
                    user_id, booking_id,
                ));
            }
        }

        Ok(booking)
    }

    /// Create a new booking from a temporary lock.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user who is creating the booking.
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
        user_id: domain::UserId,
        lock_id: domain::LockId,
        details: domain::BookingDetailsStudent,
    ) -> Result<domain::BookingId, BookingServiceError> {
        let settings = self.settings_service.get().await?;

        let lock: domain::TemporaryLock = self
            .temporary_lock_repo
            .get_by_id(lock_id.into())
            .await?
            .ok_or_else(|| BookingServiceError::TemporaryLockNotFound(lock_id))?
            .into();

        // Check if the user is authorized to use this temporary lock.
        if lock.user_id != user_id {
            return Err(BookingServiceError::TemporaryLockUnauthorized(
                user_id, lock_id,
            ));
        }

        // Check if the temporary lock has expired.
        if lock.has_expired() {
            return Err(BookingServiceError::TemporaryLockExpired(lock_id));
        }

        let mut create_booking = lock.into_booking(details);

        // Set the booking status based on the application settings.
        if settings.require_admin_approval {
            // If admin approval is required, we create a booking with the `pending` status.
            create_booking.status = domain::BookingStatus::Pending;
        } else {
            // If no admin approval is required, we create a booking with the `approved` status.
            create_booking.status = domain::BookingStatus::Approved;
        }

        let booking_id: domain::BookingId = self
            .booking_repo
            .insert(create_booking.into())
            .await?
            .into();

        // After we know the booking was created successfully, we can delete the temporary lock.
        self.temporary_lock_repo.delete(lock_id.into()).await?;

        Ok(booking_id)
    }

    /// Cancel a booking by its ID.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be canceled.
    /// - `user_id` - The ID of the user who is canceling the booking.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found, if the user is not authorized to cancel it, or if the database operation fails.
    pub async fn cancel_booking(
        &self,
        booking_id: domain::BookingId,
        user_id: domain::UserId,
    ) -> Result<(), BookingServiceError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or_else(|| BookingServiceError::BookingNotFound(booking_id))?
            .into();

        // Check if the user is authorized to cancel the booking.
        if booking.user_id != user_id {
            return Err(BookingServiceError::BookingUnauthorized(
                user_id, booking_id,
            ));
        }

        // Cancel the booking.
        // Errors will be propagated if any.
        booking.cancel()?;

        // Save to DB
        self.booking_repo.save(booking.into()).await?;

        Ok(())
    }
}
