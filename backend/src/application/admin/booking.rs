//! Booking Admin Service module.

use crate::{
    domain,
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

    /// Get a booking by its ID.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to be retrieved.
    ///
    /// # Returns
    /// The booking with the specified ID, if it exists.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_booking_by_id(
        &self,
        booking_id: domain::BookingId,
    ) -> Result<Option<domain::Booking>, AdminServiceError> {
        let booking: Option<domain::Booking> = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .map(Into::into);

        Ok(booking)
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
        booking_id: domain::BookingId,
    ) -> Result<(), AdminServiceError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.cancel()?;

        self.booking_repo.save(booking.into()).await?;

        Ok(())
    }

    /// Approve a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to approve.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the approval fails.
    pub async fn approve_booking(
        &self,
        booking_id: domain::BookingId,
    ) -> Result<(), AdminServiceError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.approve()?;

        self.booking_repo.save(booking.into()).await?;

        Ok(())
    }

    /// Reject a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to reject.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the rejection fails.
    pub async fn reject_booking(
        &self,
        booking_id: domain::BookingId,
    ) -> Result<(), AdminServiceError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.reject()?;

        self.booking_repo.save(booking.into()).await?;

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

    /// Determine conflicting bookings from a creation of a blockout
    ///
    /// # Arguments
    /// - `command` - The command object containing the details of the blockout series.
    ///
    /// # Returns
    /// A vec of conflicting bookings.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn detect_conflicting_bookings(
        &self,
        command: domain::BlockoutSeriesCommand,
    ) -> Result<Vec<domain::Booking>, AdminServiceError> {
        let dates = command.to_dates();
        let mut conflicts = vec![];
        for date in dates {
            let bookings = self
                .booking_repo
                .get_all_by_date_time_and_room(
                    date.into(),
                    command.time_id.into(),
                    command.room_id.into(),
                )
                .await?;
            for booking in bookings {
                let booking: domain::Booking = booking.into();
                match booking.status {
                    domain::BookingStatus::Pending | domain::BookingStatus::Approved => {
                        conflicts.push(booking);
                    }
                    _ => {
                        // Other statuses (e.g., Cancelled, Rejected) are ignored
                    }
                }
            }
        }
        Ok(conflicts)
    }

    /// Create a series of admin blockouts.
    ///
    /// # Warning
    /// This method will automatically resolve conflicts by cancelling or rejecting existing bookings
    ///
    /// # Arguments
    /// - `admin_id` - The ID of the admin creating the blockout series.
    /// - `command` - The command object containing the details of the blockout series.
    ///
    /// # Returns
    /// A vector of booking IDs for the created blockouts.
    ///
    /// # Errors
    /// Returns an error if the blockout series cannot be created or if the repository operation fails.
    pub async fn create_admin_blockout_series(
        &self,
        admin_id: domain::UserId,
        command: domain::BlockoutSeriesCommand,
    ) -> Result<Vec<domain::BookingId>, AdminServiceError> {
        let dates = command.to_dates();
        let mut ids = vec![];

        for date in dates {
            // // Optional: skip or fail on conflict
            // if self
            //     .booking_repo
            //     .exists_conflict(date, payload.time_id.into(), payload.room_id.into())
            //     .await?
            // {
            //     return Err(AdminServiceError::Conflict(
            //         date,
            //         payload.time_id.into(),
            //         payload.room_id.into(),
            //     ));
            // }
            //
            // if self
            //     .lock_repo
            //     .exists_conflict(date, payload.time_id.into(), payload.room_id.into())
            //     .await?
            // {
            //     return Err(AdminServiceError::LockConflict(
            //         date,
            //         payload.time_id.into(),
            //         payload.room_id.into(),
            //     ));
            // }

            // Auto resolve the conflicts by cancelling or rejecting existing bookings first
            let existing_bookings = self
                .booking_repo
                .get_all_by_date_time_and_room(
                    date.into(),
                    command.time_id.into(),
                    command.room_id.into(),
                )
                .await?;

            for booking in existing_bookings {
                let booking: domain::Booking = booking.into();
                match booking.status {
                    domain::BookingStatus::Pending => {
                        self.reject_booking(booking.id).await?;
                    }
                    domain::BookingStatus::Approved => {
                        self.force_cancel_booking(booking.id).await?;
                    }
                    _ => {
                        // Other statuses (e.g., Cancelled, Rejected) are ignored
                    }
                }
            }

            let blockout = domain::CreateBooking::new_admin_blockout(
                admin_id.clone(),
                command.room_id,
                date,
                command.time_id,
                command.reason.clone(),
            );

            let id: domain::BookingId = self.booking_repo.insert(blockout.into()).await?.into();
            ids.push(id);
        }

        Ok(ids)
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
