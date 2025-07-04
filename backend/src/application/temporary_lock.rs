//! Temporary lock service module.

use std::sync::Arc;

use chrono::Utc;
use tracing::warn;

use crate::{
    domain,
    error::TemporaryLockServiceError,
    infrastructure::repository::{BookingRepository, TemporaryLockRepository},
};

use super::SettingsService;

/// Temporary lock serice struct.
#[derive(Debug, Clone)]
pub struct TemporaryLockService {
    temporary_lock_repo: Arc<TemporaryLockRepository>,
    booking_repo: Arc<BookingRepository>,
    settings_service: SettingsService,
}

impl TemporaryLockService {
    /// Creates a new instance of `TemporaryLockService`.
    ///
    /// # Arguments
    /// - `temporary_lock_repo` - An instance of `TemporaryLockRepository` wrapped in an `Arc`.
    /// - `booking_repo` - An instance of `BookingRepository` wrapped in an `Arc`.
    /// - `settings_service` - An instance of `SettingsService`
    ///
    /// # Returns
    /// An instance of `TemporaryLockService`.
    pub fn new(
        temporary_lock_repo: impl Into<Arc<TemporaryLockRepository>>,
        booking_repo: impl Into<Arc<BookingRepository>>,
        settings_service: SettingsService,
    ) -> Self {
        Self {
            temporary_lock_repo: temporary_lock_repo.into(),
            booking_repo: booking_repo.into(),
            settings_service,
        }
    }

    /// Create a temporary lock for a date, time slot, and room.
    ///
    /// # Arguments
    /// - `user_id` - The ID of the user creating the temporary lock.
    /// - `date` - The date for which to create the temporary lock.
    /// - `time_id` - The time slot for which to create the temporary lock.
    /// - `room_id` - The ID of the room for which to create the temporary lock.
    ///
    /// # Returns
    /// The Temporary Lock object if successful.
    ///
    /// # Errors
    /// Returns an error if the lock conflicts with an existing booking or lock, or if the database operation fails.
    pub async fn create_temporary_lock(
        &self,
        user_id: domain::UserId,
        date: domain::BookingDate,
        time_id: domain::TimeId,
        room_id: domain::RoomId,
    ) -> Result<domain::TemporaryLock, TemporaryLockServiceError> {
        let settings: domain::SystemSettings = self.settings_service.get().await?;

        // Check if the date is too far in the future.
        if settings.is_date_too_far_in_future(date.into()) {
            warn!(
                "User {} attempted to create a temporary lock for date {}, time {}, and room {} but the date is too far in the future.",
                user_id, date, time_id, room_id
            );
            return Err(TemporaryLockServiceError::DateTooFarInFuture);
        }

        // Check the lock repository for existing, non expired locks.
        // One return here since there can only be one lock per date, time, and room.
        let existing_locks: Vec<domain::TemporaryLock> = self
            .temporary_lock_repo
            .get_by_date_time_and_room(date.into(), time_id.into(), room_id.into())
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        for lock in existing_locks {
            // If a lock exists, check if it has expired.
            // If it has, we can proceed to create a new lock.
            if !lock.has_expired() {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but a non-expired lock already exists.",
                    user_id, date, time_id, room_id
                );
                return Err(TemporaryLockServiceError::Conflict);
            }
        }

        // Check the booking repository for existing bookings.
        // Vec here because we don't know if we have inactive bookings on the same date, time, and room.
        let existing_bookings: Vec<domain::Booking> = self
            .booking_repo
            .get_all_by_date_time_and_room(date.into(), time_id.into(), room_id.into())
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        for booking in existing_bookings {
            // If a booking exists, check if it is active.
            if booking.is_active() {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but an active booking already exists: {:?}",
                    user_id, date, time_id, room_id, booking,
                );
                return Err(TemporaryLockServiceError::Conflict);
            }
        }

        // Check if the user has reached the maximum bookings per week.
        if let Some(max_bookings_per_week) = settings.max_bookings_per_week {
            // Skip check and error if the maximum bookings per week is set to 0.
            if max_bookings_per_week == 0 {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but the maximum bookings per week is set to 0.",
                    user_id, date, time_id, room_id
                );
                return Err(TemporaryLockServiceError::WeeklyLimitExceeded);
            }

            let count_bookings_this_week = self
                .booking_repo
                .get_active_bookings_count_in_same_week(user_id.to_string(), date.into())
                .await?;

            if count_bookings_this_week >= max_bookings_per_week {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but has reached the maximum bookings per week: {}",
                    user_id, date, time_id, room_id, count_bookings_this_week
                );
                return Err(TemporaryLockServiceError::WeeklyLimitExceeded);
            }
        }

        // Check if the user has reached the maximum bookings per day.
        if let Some(max_bookings_per_day) = settings.max_bookings_per_day {
            // Skip check and error if the maximum bookings per day is set to 0.
            if max_bookings_per_day == 0 {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but the maximum bookings per day is set to 0.",
                    user_id, date, time_id, room_id
                );
                return Err(TemporaryLockServiceError::DailyLimitExceeded);
            }

            let count_bookings_today = self
                .booking_repo
                .get_active_bookings_count_in_date(user_id.to_string(), date.into())
                .await?;

            if count_bookings_today >= max_bookings_per_day {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but has reached the maximum bookings per day: {}",
                    user_id, date, time_id, room_id, count_bookings_today
                );
                return Err(TemporaryLockServiceError::DailyLimitExceeded);
            }
        }
        // Get the duration for which the temporary lock should be valid from the settings service.
        let lock_duration = settings.temporary_lock_duration();

        // Create a temporary lock in the repository.
        let expires_at = Utc::now() + lock_duration;
        let lock: domain::CreateTemporaryLock = domain::CreateTemporaryLock {
            id: None,
            user_id,
            room_id,
            time_id,
            date,
            expires_at: expires_at.into(),
        };

        let lock_id: domain::LockId = self.temporary_lock_repo.insert(lock.into()).await?.into();
        let lock: domain::TemporaryLock = self
            .temporary_lock_repo
            .get_by_id(lock_id.into())
            .await?
            .ok_or_else(|| TemporaryLockServiceError::NotFound(lock_id))?
            .into();

        Ok(lock)
    }

    /// Get a temporary lock by its ID.
    ///
    /// # Arguments
    /// - `lock_id` - The ID of the temporary lock to retrieve.
    ///
    /// # Returns
    /// The Temporary Lock object if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_temporary_lock(
        &self,
        lock_id: domain::LockId,
    ) -> Result<Option<domain::TemporaryLock>, TemporaryLockServiceError> {
        Ok(self
            .temporary_lock_repo
            .get_by_id(lock_id.into())
            .await?
            .map(Into::into))
    }
}
