//! Booking service module.

use std::sync::Arc;

use crate::{
    domain::{self, OffsetPage},
    error::{AppError, RepoInternalExt, RepoOptionExt, RepoResultExt},
    infrastructure::repository::{BookingRepository, QueryOptions, TemporaryLockRepository},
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

    /// STUDENT: Paginated list of **own** bookings with filters/sort.
    ///
    /// Any provided `filters.user_id` is ignored/overridden with the caller's user id.
    ///
    /// # Errors
    /// Returns an error if the database method fails.
    pub async fn get_my_bookings_page(
        &self,
        user: &domain::User,
        mut filters: domain::BookingFilters,
        sort_key: domain::BookingSortKey,
        sort_dir: domain::SortDir,
        page: domain::OffsetLimit,
        with_count: bool,
    ) -> Result<domain::OffsetPage<domain::Booking>, AppError> {
        // Hard-scope to the caller
        filters.user_id = Some(user.id.clone());

        let page = self
            .booking_repo
            .get_by_offset_filter(
                filters.into(),  // domain -> infra
                sort_key.into(), // domain -> infra
                sort_dir.into(), // domain -> infra
                page,            // domain OffsetLimit is already shared in repo
                with_count,
            )
            .await
            .map_repo_internal()?;

        // Map infra -> domain while preserving pagination metadata
        Ok(OffsetPage {
            items: page.items.into_iter().map(Into::into).collect(),
            total: page.total,
            offset: page.offset,
            limit: page.limit,
        })
    }

    /// ADMIN: Paginated list of bookings with filters/sort.
    ///
    /// Requires admin. Returns `OffsetPage<Booking>` with optional total count.
    ///
    /// # Errors
    /// Returns `AppError::Forbidden` if the user is not an admin.
    /// Returns `AppError` if the repository operation fails.
    pub async fn get_all_bookings_admin_page(
        &self,
        user: &domain::User,
        filters: domain::BookingFilters,
        sort_key: domain::BookingSortKey,
        sort_dir: domain::SortDir,
        page: domain::OffsetLimit,
        with_count: bool,
    ) -> Result<domain::OffsetPage<domain::Booking>, AppError> {
        user.require_admin()?;

        let page = self
            .booking_repo
            .get_by_offset_filter(
                filters.into(),  // domain -> infra
                sort_key.into(), // domain -> infra
                sort_dir.into(), // domain -> infra
                page,
                with_count,
            )
            .await
            .map_repo_internal()?;

        Ok(OffsetPage {
            items: page.items.into_iter().map(Into::into).collect(),
            total: page.total,
            offset: page.offset,
            limit: page.limit,
        })
    }

    /// Gets user's bookings by their `UserId`.
    ///
    /// # Arguments
    /// - `user` -  User entity.
    ///
    /// # Returns
    /// A vec of bookings associated with the user.
    ///
    /// # Errors
    /// Returns an error if the database method fails.
    #[deprecated(note = "Use `get_my_bookings_page` instead for pagination and filtering.")]
    pub async fn get_user_bookings(
        &self,
        user: &domain::User,
        offset: u64,
        limit: u64,
    ) -> Result<Vec<domain::Booking>, AppError> {
        Ok(self
            .booking_repo
            .get_all_by_user_id(
                user.id.as_str(),
                QueryOptions::new().offset(offset).limit(limit),
            )
            .await
            .map_repo_internal()?
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>())
    }

    /// ADMIN: Get all bookings
    ///
    /// # Returns
    /// A vec of all bookings.
    ///
    /// # Errors
    /// Returns an error if the bookings cannot be retrieved from the repository.
    #[deprecated(note = "Use `get_all_bookings_admin_page` instead for pagination and filtering.")]
    pub async fn get_all_bookings_admin(
        &self,
        user: &domain::User,
        offset: u64,
        limit: u64,
    ) -> Result<Vec<domain::Booking>, AppError> {
        if !user.is_admin() {
            return Err(AppError::Forbidden);
        }

        let bookings = self
            .booking_repo
            .get_all(QueryOptions::new().offset(offset).limit(limit))
            .await
            .map_repo_internal()?;
        Ok(bookings.into_iter().map(Into::into).collect())
    }

    /// Get a booking by its ID.
    ///
    /// # Arguments
    /// - `user` - The user who is attempting to retrieve the booking.
    /// - `booking_id` - The ID of the booking to be retrieved.
    ///
    /// # Returns
    /// The booking with the specified ID, if it exists.
    ///
    /// # Errors
    /// Returns an error if it doesn't exist, the user does not own the booking, or if the database operation fails.
    pub async fn get_booking_by_id(
        &self,
        user: &domain::User,
        booking_id: domain::BookingId,
    ) -> Result<domain::Booking, AppError> {
        let booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await
            .map_repo_none(AppError::BookingNotFound)?
            .into();

        // Check if the booking belongs to the user if it exists or if the user is an admin.
        if booking.user_id != user.id && !user.is_admin() {
            return Err(AppError::Forbidden);
        }

        Ok(booking)
    }

    /// Create a new booking from a temporary lock.
    ///
    /// # Arguments
    /// - `user` - The user who is creating the booking.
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
        user: &domain::User,
        lock_id: domain::LockId,
        details: domain::BookingDetailsStudent,
    ) -> Result<domain::BookingId, AppError> {
        let settings = self.settings_service.get().await?;

        // Get the temporary lock by its ID.
        let lock: domain::TemporaryLock = self
            .temporary_lock_repo
            .get_by_id(lock_id.into())
            .await
            .map_repo_none(AppError::TemporaryLockNotFound)?
            .into();

        // Check if the user is authorized to use this temporary lock.
        // No, admins should not be able to access locks they did not create.
        if lock.user_id != user.id {
            return Err(AppError::Forbidden);
        }

        // Check if the temporary lock has expired.
        if lock.has_expired() {
            return Err(AppError::TemporaryLockExpired);
        }

        // Convert the temporary lock into a booking.
        let mut create_booking = lock.into_booking(details);

        // Set the booking status based on the application settings.
        if settings.require_admin_approval {
            // If admin approval is required, we create a booking with the `pending` status.
            create_booking.status = domain::BookingStatus::Pending;
        } else {
            // If no admin approval is required, we create a booking with the `approved` status.
            create_booking.status = domain::BookingStatus::Approved;
        }

        // Insert the booking into the repository.
        let booking_id: domain::BookingId = self
            .booking_repo
            .insert(create_booking.into())
            .await
            .map_repo_internal()?
            .into();

        // After we know the booking was created successfully, we can delete the temporary lock.
        self.temporary_lock_repo
            .delete(lock_id.into())
            .await
            .map_repo_internal()?;

        Ok(booking_id)
    }

    /// Cancel a booking by its ID.
    ///
    /// Admins can cancel any booking, while users can only cancel their own bookings.
    ///
    /// # Arguments
    /// - `user` - The user who is attempting to cancel the booking.
    /// - `booking_id` - The ID of the booking to be canceled.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found, if the user is not authorized to cancel it, or if the database operation fails.
    pub async fn cancel_booking(
        &self,
        user: &domain::User,
        booking_id: domain::BookingId,
    ) -> Result<(), AppError> {
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await
            .map_repo_none(AppError::BookingNotFound)?
            .into();

        // Check if the user is authorized to cancel the booking.
        if booking.user_id != user.id && !user.is_admin() {
            return Err(AppError::Forbidden);
        }

        // Cancel the booking.
        // Errors will be propagated if any.
        booking.cancel()?;

        // Save to DB
        self.booking_repo
            .save(booking.into())
            .await
            .map_repo(AppError::BookingNotFound)?;

        Ok(())
    }

    /// Approve a booking.
    ///
    /// Only admins can approve bookings.
    ///
    /// # Arguments
    /// - `user` - The user who is approving the booking (typically an admin).
    /// - `booking_id` - The ID of the booking to approve.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the approval fails.
    pub async fn approve_booking(
        &self,
        user: &domain::User,
        booking_id: domain::BookingId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await
            .map_repo_none(AppError::BookingNotFound)?
            .into();

        booking.approve()?;

        self.booking_repo
            .save(booking.into())
            .await
            .map_repo(AppError::BookingNotFound)?;

        Ok(())
    }

    /// Reject a booking.
    ///
    /// Only admins can reject bookings.
    ///
    /// # Arguments
    /// - `user` - The user who is rejecting the booking (typically an admin).
    /// - `booking_id` - The ID of the booking to reject.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the rejection fails.
    pub async fn reject_booking(
        &self,
        user: &domain::User,
        booking_id: domain::BookingId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await
            .map_repo_none(AppError::BookingNotFound)?
            .into();

        booking.reject()?;

        self.booking_repo
            .save(booking.into())
            .await
            .map_repo(AppError::BookingNotFound)?;

        Ok(())
    }

    /// Create an admin blockout
    ///
    /// Only admins can create blockouts.
    ///
    /// # Arguments
    /// - `user` - The user who is creating the blockout (typically an admin).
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
        user: &domain::User,
        date: domain::BookingDate,
        time_id: domain::TimeId,
        room_id: domain::RoomId,
        details: domain::BookingDetailsAdminBlockout,
    ) -> Result<domain::BookingId, AppError> {
        user.require_admin()?;

        let blockout = domain::CreateBooking::new_admin_blockout(
            user.id.clone(),
            room_id,
            date,
            time_id,
            details,
        );

        let id: domain::BookingId = self
            .booking_repo
            .insert(blockout.into())
            .await
            .map_repo_internal()?
            .into();

        Ok(id)
    }

    /// Determine conflicting bookings from a creation of a blockout
    ///
    /// Only admins can check for conflicts.
    ///
    /// # Arguments
    /// - `user` - The user who is checking for conflicts (typically an admin).
    /// - `command` - The command object containing the details of the blockout series.
    ///
    /// # Returns
    /// A vec of conflicting bookings.
    ///
    /// # Errors
    /// Returns an error if the repository operation fails.
    pub async fn detect_conflicting_bookings(
        &self,
        user: &domain::User,
        command: domain::BlockoutSeriesCommand,
    ) -> Result<Vec<domain::Booking>, AppError> {
        user.require_admin()?;

        let dates = command.to_dates();
        let mut conflicts = vec![];

        // Iterate over each date in the series
        for date in dates {
            // Get all bookings for the specified date, time, and room
            let bookings = self
                .booking_repo
                .get_all_by_date_time_and_room(
                    date.into(),
                    command.time_id.into(),
                    command.room_id.into(),
                )
                .await
                .map_repo_internal()?;

            for booking in bookings {
                let booking: domain::Booking = booking.into();
                match booking.status {
                    // Active statuses that indicate a conflict
                    domain::BookingStatus::Pending
                    | domain::BookingStatus::Approved
                    | domain::BookingStatus::AdminBlockout => {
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
    /// Only admins can create blockout series.
    ///
    /// # Warning
    /// This method will automatically resolve conflicts by cancelling or rejecting existing bookings
    ///
    /// # Arguments
    /// - `user` - The user who is creating the blockout series (typically an admin).
    /// - `command` - The command object containing the details of the blockout series.
    ///
    /// # Returns
    /// A vector of booking IDs for the created blockouts.
    ///
    /// # Errors
    /// Returns an error if the blockout series cannot be created or if the repository operation fails.
    pub async fn create_admin_blockout_series(
        &self,
        user: &domain::User,
        command: domain::BlockoutSeriesCommand,
    ) -> Result<Vec<domain::BookingId>, AppError> {
        let dates = command.to_dates();
        let mut ids = vec![];

        for date in dates {
            // Auto resolve the conflicts by cancelling or rejecting existing bookings first
            let existing_bookings = self
                .booking_repo
                .get_all_by_date_time_and_room(
                    date.into(),
                    command.time_id.into(),
                    command.room_id.into(),
                )
                .await
                .map_repo_internal()?;

            for booking in existing_bookings {
                let booking: domain::Booking = booking.into();
                match booking.status {
                    domain::BookingStatus::Pending => {
                        self.reject_booking(user, booking.id).await?;
                    }
                    domain::BookingStatus::Approved => {
                        self.cancel_booking(user, booking.id).await?;
                    }
                    domain::BookingStatus::AdminBlockout => {
                        self.cancel_booking(user, booking.id).await?;
                    }
                    _ => {
                        // Other statuses (e.g., Cancelled, Rejected) are ignored
                    }
                }
            }

            let blockout = domain::CreateBooking::new_admin_blockout(
                user.id.clone(),
                command.room_id,
                date,
                command.time_id,
                command.reason.clone(),
            );

            let id: domain::BookingId = self
                .booking_repo
                .insert(blockout.into())
                .await
                .map_repo_internal()?
                .into();
            ids.push(id);
        }

        Ok(ids)
    }
}
