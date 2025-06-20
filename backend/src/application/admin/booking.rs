//! Booking Admin Service module.

use crate::{
    domain::{self, BookingId},
    error::AdminServiceError,
    infrastructure::repository::{BookingRepository, QueryOptions},
};
use std::sync::Arc;

/// Booking Admin Service struct.
#[derive(Debug, Clone)]
pub struct BookingAdminService {
    booking_repo: Arc<BookingRepository>,
}

impl BookingAdminService {
    /// Creates a new instance of `BookingAdminService`.
    ///
    /// # Arguments
    /// - `booking_repo` - An instance of `BookingRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `BookingAdminService`.
    pub fn new(booking_repo: impl Into<Arc<BookingRepository>>) -> Self {
        Self {
            booking_repo: booking_repo.into(),
        }
    }

    /// Force cancel a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to cancel.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the cancellation fails.
    pub async fn force_cancel_booking(
        &self,
        booking_id: BookingId,
    ) -> Result<(), AdminServiceError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.cancel()?;
        Ok(())
    }

    /// Approve a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to approve.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the approval fails.
    pub async fn approve_booking(&self, booking_id: BookingId) -> Result<(), AdminServiceError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.approve()?;
        Ok(())
    }

    /// Reject a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to reject.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the rejection fails.
    pub async fn reject_booking(&self, booking_id: BookingId) -> Result<(), AdminServiceError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.reject()?;
        Ok(())
    }

    /// Create an admin blockout
    ///
    /// # Arguments
    /// - `admin_id` - The ID of the admin creating the blockout
    /// - `date` - The date of the blockout
    /// - `time_id` - The time slot ID of the blockout
    /// - `room_id` - The ID of the room to block out
    /// - `details` - Details of the blockout
    ///
    /// # Returns
    /// The ID of the created blockout.
    ///
    /// # Errors
    /// Returns an error if the blockout cannot be created, such as if the room or time slot does
    /// not exist.
    pub async fn create_admin_blockout(
        &self,
        admin_id: domain::UserId,
        date: domain::BookingDate,
        time_id: domain::TimeId,
        room_id: domain::RoomId,
        details: domain::BookingDetailsAdminBlockout,
    ) -> Result<domain::BookingId, AdminServiceError> {
        let blockout =
            domain::CreateBooking::new_admin_blockout(admin_id, room_id, date, time_id, details);
        let id: domain::BookingId = self.booking_repo.insert(blockout.into()).await?.into();
        Ok(id)
    }

    /// Get all bookings
    ///
    /// # Returns
    /// A vec of all bookings.
    ///
    /// # Errors
    /// Returns an error if the bookings cannot be retrieved from the repository.
    pub async fn get_all_bookings(&self) -> Result<Vec<domain::Booking>, AdminServiceError> {
        let bookings = self.booking_repo.get_all(QueryOptions::new()).await?;
        Ok(bookings.into_iter().map(Into::into).collect())
    }
}
