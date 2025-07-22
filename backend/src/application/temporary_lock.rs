//! Temporary lock service module.

use std::sync::Arc;

use chrono::Utc;
use tracing::warn;

use crate::{
    domain,
    error::{AppError, RepoInternalExt, RepoOptionExt},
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
    /// - `user` - The user who is creating the temporary lock.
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
        user: &domain::User,
        date: domain::BookingDate,
        time_id: domain::TimeId,
        room_id: domain::RoomId,
    ) -> Result<domain::TemporaryLock, AppError> {
        let settings: domain::SystemSettings = self.settings_service.get().await?;

        // Check if the date is too far in the future.
        if settings.is_date_too_far_in_future(date.into()) {
            warn!(
                "User {} attempted to create a temporary lock for date {}, time {}, and room {} but the date is too far in the future.",
                user.id, date, time_id, room_id
            );
            return Err(AppError::TemporaryLockDateTooFarInFuture);
        }

        // Check the lock repository for existing, non expired locks.
        // One return here since there can only be one lock per date, time, and room.
        let existing_locks: Vec<domain::TemporaryLock> = self
            .temporary_lock_repo
            .get_by_date_time_and_room(date.into(), time_id.into(), room_id.into())
            .await
            .map_repo_internal()?
            .into_iter()
            .map(Into::into)
            .collect();

        for lock in existing_locks {
            // If a lock exists, check if it has expired.
            // If it has, we can proceed to create a new lock.
            if !lock.has_expired() {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but a non-expired lock already exists.",
                    user.id, date, time_id, room_id
                );
                return Err(AppError::TemporaryLockConflict);
            }
        }

        // Check the booking repository for existing bookings.
        // Vec here because we don't know if we have inactive bookings on the same date, time, and room.
        let existing_bookings: Vec<domain::Booking> = self
            .booking_repo
            .get_all_by_date_time_and_room(date.into(), time_id.into(), room_id.into())
            .await
            .map_repo_internal()?
            .into_iter()
            .map(Into::into)
            .collect();

        for booking in existing_bookings {
            // If a booking exists, check if it is active.
            if booking.is_active() {
                warn!(
                    "User {} attempted to create a temporary lock for date {}, time {}, and room {} but an active booking already exists: {:?}",
                    user.id, date, time_id, room_id, booking,
                );
                return Err(AppError::TemporaryLockConflict);
            }
        }

        // Check if the user has reached the maximum bookings per week.
        if let Some(max_bookings_per_week) = settings.max_bookings_per_week {
            if max_bookings_per_week > 0 {
                let count_bookings_this_week = self
                    .booking_repo
                    .get_active_bookings_count_in_same_week(user.id.to_string(), date.into())
                    .await
                    .map_repo_internal()?;

                if count_bookings_this_week >= max_bookings_per_week {
                    warn!(
                        "User {} attempted to create a temporary lock for date {}, time {}, and room {} but has reached the maximum bookings per week: {}",
                        user.id, date, time_id, room_id, count_bookings_this_week
                    );
                    return Err(AppError::TemporaryLockWeeklyLimitExceeded);
                }
            }
        }
        // Check if the user has reached the maximum bookings per day.
        if let Some(max_bookings_per_day) = settings.max_bookings_per_day {
            if max_bookings_per_day > 0 {
                let count_bookings_today = self
                    .booking_repo
                    .get_active_bookings_count_in_date(user.id.to_string(), date.into())
                    .await
                    .map_repo_internal()?;

                if count_bookings_today >= max_bookings_per_day {
                    warn!(
                        "User {} attempted to create a temporary lock for date {}, time {}, and room {} but has reached the maximum bookings per day: {}",
                        user.id, date, time_id, room_id, count_bookings_today
                    );
                    return Err(AppError::TemporaryLockDailyLimitExceeded);
                }
            }
        }
        // Get the duration for which the temporary lock should be valid from the settings service.
        let lock_duration = settings.temporary_lock_duration();

        // Create a temporary lock in the repository.
        let expires_at = Utc::now() + lock_duration;
        let lock: domain::CreateTemporaryLock = domain::CreateTemporaryLock {
            id: None,
            user_id: user.id.clone(),
            room_id,
            time_id,
            date,
            expires_at: expires_at.into(),
        };

        // Insert the lock into the repository.
        let lock_id: domain::LockId = self
            .temporary_lock_repo
            .insert(lock.into())
            .await
            .map_repo_internal()?
            .into();

        // Retrieve the newly created lock from the repository.
        let lock: domain::TemporaryLock = self
            .temporary_lock_repo
            .get_by_id(lock_id.into())
            .await
            .map_repo_none(AppError::TemporaryLockNotFound)?
            .into();

        Ok(lock)
    }

    /// Get a temporary lock by its ID.
    ///
    /// # Arguments
    /// - `user` - The user who is retrieving the temporary lock.
    /// - `lock_id` - The ID of the temporary lock to retrieve.
    ///
    /// # Returns
    /// The Temporary Lock object if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the lock does not belong to the user.
    pub async fn get_temporary_lock_by_id(
        &self,
        user: &domain::User,
        lock_id: domain::LockId,
    ) -> Result<domain::TemporaryLock, AppError> {
        let lock: domain::TemporaryLock = self
            .temporary_lock_repo
            .get_by_id(lock_id.into())
            .await
            .map_repo_none(AppError::TemporaryLockNotFound)?
            .into();

        // Ensure ownership of the lock.
        if lock.user_id != user.id {
            return Err(AppError::Forbidden);
        }

        // Check if the lock has expired.
        if lock.has_expired() {
            return Err(AppError::TemporaryLockExpired);
        }

        Ok(lock)
    }
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use std::sync::Arc;

    use crate::{
        application::{SettingsService, TemporaryLockService},
        domain,
        error::AppError,
        infrastructure::{
            repository::{
                BookingRepository, RoomRepository, SettingsRepository, TemporaryLockRepository,
                TimeSlotRepository, UserRepository,
            },
            services::{
                availability_cache::AvailabilityCacheService,
                availability_query::AvailabilityQueryService,
            },
        },
    };

    async fn make_user(user_repo: UserRepository, id: domain::UserId) -> domain::User {
        let user = domain::CreateUser {
            id: id.clone(),
            name: "Test User".to_string(),
            role: domain::UserRole::Student,
            password_hash: "placeholder".into(),
        };

        // Insert the user into the database.
        user_repo
            .insert(user.into())
            .await
            .expect("Failed to insert test user");

        // Retrieve the user from the database.
        user_repo
            .get_by_id(&id.to_string())
            .await
            .expect("Failed to retrieve test user")
            .expect("Test user not found")
            .into()
    }

    async fn make_service(
        pool: PgPool,
    ) -> (
        TemporaryLockService,
        UserRepository,
        domain::RoomId,
        domain::TimeId,
    ) {
        let settings_service =
            SettingsService::new(Arc::new(SettingsRepository::new(pool.clone())));

        let availability_query = AvailabilityQueryService::new(pool.clone());
        let availability_cache = AvailabilityCacheService::new(pool.clone(), availability_query);

        let room_repo = Arc::new(RoomRepository::new(
            pool.clone(),
            availability_cache.clone(),
            settings_service.clone(),
        ));
        let time_repo = Arc::new(TimeSlotRepository::new(
            pool.clone(),
            availability_cache.clone(),
            settings_service.clone(),
        ));
        let booking_repo = Arc::new(BookingRepository::new(
            pool.clone(),
            availability_cache.clone(),
        ));
        let lock_repo = Arc::new(TemporaryLockRepository::new(
            pool.clone(),
            availability_cache,
        ));

        let user_repo = UserRepository::new(pool.clone());

        let room_id = room_repo
            .insert(
                domain::CreateRoom {
                    id: None,
                    name: "Room A".into(),
                }
                .into(),
            )
            .await
            .unwrap()
            .into();

        let time_id = time_repo
            .insert(
                domain::CreateTimeSlot {
                    id: None,
                    name: "test time slot".into(),
                    start_time: chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                    end_time: chrono::NaiveTime::from_hms_opt(10, 0, 0).unwrap(),
                    student_bookable: true,
                }
                .into(),
            )
            .await
            .unwrap()
            .into();

        let service = TemporaryLockService::new(lock_repo, booking_repo, settings_service);

        (service, user_repo, room_id, time_id)
    }

    #[sqlx::test]
    async fn create_and_retrieve_temporary_lock(pool: PgPool) {
        let (service, user_repo, room_id, time_id) = make_service(pool).await;
        let user = make_user(user_repo.clone(), "TEST001".into()).await;
        let date = chrono::Utc::now().date_naive();

        // create
        let lock = service
            .create_temporary_lock(&user, date.into(), time_id, room_id)
            .await
            .unwrap();

        assert_eq!(lock.user_id, user.id);
        assert_eq!(lock.date, domain::BookingDate::from(date));
        assert_eq!(lock.room_id, room_id);
        assert_eq!(lock.time_id, time_id);
        assert!(!lock.has_expired());

        // retrieve
        let retrieved = service
            .get_temporary_lock_by_id(&user, lock.id)
            .await
            .unwrap();

        assert_eq!(retrieved.id, lock.id);
    }

    #[sqlx::test]
    async fn cannot_access_other_users_lock(pool: PgPool) {
        let (service, user_repo, room_id, time_id) = make_service(pool).await;
        let user1 = make_user(user_repo.clone(), "USER001".into()).await;
        let user2 = make_user(user_repo.clone(), "USER002".into()).await;
        let date = chrono::Utc::now().date_naive();

        let lock = service
            .create_temporary_lock(&user1, date.into(), time_id, room_id)
            .await
            .unwrap();

        let result = service.get_temporary_lock_by_id(&user2, lock.id).await;

        assert!(matches!(result, Err(crate::error::AppError::Forbidden)));
    }

    #[sqlx::test]
    async fn cannot_retrieve_expired_lock(pool: PgPool) {
        let (service, user_repo, room_id, time_id) = make_service(pool).await;
        let user = make_user(user_repo.clone(), "EXPIRED".into()).await;
        let date = chrono::Utc::now().date_naive();

        // Insert manually expired lock

        let lock_repo = Arc::clone(&service.temporary_lock_repo);
        let expired_at = chrono::Utc::now() - chrono::Duration::minutes(1);

        let id: domain::LockId = lock_repo
            .insert(
                domain::CreateTemporaryLock {
                    id: None,
                    user_id: user.id.clone(),
                    room_id,
                    time_id,
                    date: date.into(),
                    expires_at: expired_at.into(),
                }
                .into(),
            )
            .await
            .unwrap()
            .into();

        let result = service.get_temporary_lock_by_id(&user, id).await;
        assert!(matches!(result, Err(AppError::TemporaryLockExpired)));
    }

    #[sqlx::test]
    async fn cannot_create_if_nonexpired_lock_exists(pool: PgPool) {
        let (service, user_repo, room_id, time_id) = make_service(pool).await;
        let user = make_user(user_repo.clone(), "LOCKCONFLICT".into()).await;
        let date = chrono::Utc::now().date_naive();

        // Create valid lock
        service
            .create_temporary_lock(&user, date.into(), time_id, room_id)
            .await
            .unwrap();

        // Create again (conflict)
        let result = service
            .create_temporary_lock(&user, date.into(), time_id, room_id)
            .await;

        assert!(matches!(result, Err(AppError::TemporaryLockConflict)));
    }

    #[sqlx::test]
    async fn cannot_create_if_active_booking_exists(pool: PgPool) {
        use crate::domain::BookingStatus;

        let (service, user_repo, room_id, time_id) = make_service(pool).await;
        let user = make_user(user_repo.clone(), "BOOKCONFLICT".into()).await;
        let date = chrono::Utc::now().date_naive();

        // Create a booking manually with approved status
        let booking_repo = Arc::clone(&service.booking_repo);
        booking_repo
            .insert(
                domain::CreateBooking {
                    id: None,
                    user_id: user.id.clone(),
                    room_id,
                    time_id,
                    date: date.into(),
                    status: BookingStatus::Approved,
                    details: domain::BookingDetails::Student(domain::BookingDetailsStudent {
                        purpose: "test".into(),
                        attendees: "test".into(),
                        requirements: "test".into(),
                    }),
                }
                .into(),
            )
            .await
            .unwrap();

        let result = service
            .create_temporary_lock(&user, date.into(), time_id, room_id)
            .await;

        assert!(matches!(result, Err(AppError::TemporaryLockConflict)));
    }

    #[sqlx::test]
    async fn cannot_create_if_weekly_quota_exceeded(pool: PgPool) {
        let (service, user_repo, room_id, time_id) = make_service(pool.clone()).await;
        let user = make_user(user_repo.clone(), "WEEKQUOTA".into()).await;
        let today = chrono::Utc::now().date_naive();

        let settings_repo = SettingsRepository::new(pool);
        settings_repo
            .save(
                crate::domain::ModifySettingsCommand {
                    max_bookings_per_week: Some(0),
                    max_bookings_per_day: Some(0),
                    temporary_lock_minutes: 0,
                    max_days_in_advance: Some(0),
                    require_admin_approval: true,
                }
                .into(),
            )
            .await
            .unwrap();

        let result = service
            .create_temporary_lock(&user, today.into(), time_id, room_id)
            .await;

        assert!(matches!(
            result,
            Err(AppError::TemporaryLockWeeklyLimitExceeded)
        ));
    }

    #[sqlx::test]
    async fn cannot_create_if_daily_quota_exceeded(pool: PgPool) {
        let (service, user_repo, room_id, time_id) = make_service(pool.clone()).await;
        let user = make_user(user_repo.clone(), "DAYQUOTA".into()).await;
        let today = chrono::Utc::now().date_naive();

        let settings_repo = SettingsRepository::new(pool);
        settings_repo
            .save(
                crate::domain::ModifySettingsCommand {
                    max_bookings_per_week: Some(0),
                    max_bookings_per_day: Some(0),
                    temporary_lock_minutes: 0,
                    max_days_in_advance: Some(0),
                    require_admin_approval: true,
                }
                .into(),
            )
            .await
            .unwrap();

        let result = service
            .create_temporary_lock(&user, today.into(), time_id, room_id)
            .await;

        assert!(matches!(
            result,
            Err(AppError::TemporaryLockDailyLimitExceeded)
        ));
    }

    #[sqlx::test]
    async fn cannot_create_if_date_too_far(pool: PgPool) {
        let (service, user_repo, room_id, time_id) = make_service(pool.clone()).await;
        let user = make_user(user_repo.clone(), "FARFUTURE".into()).await;

        let settings_repo = SettingsRepository::new(pool);
        settings_repo
            .save(
                crate::domain::ModifySettingsCommand {
                    max_bookings_per_week: Some(0),
                    max_bookings_per_day: Some(0),
                    temporary_lock_minutes: 0,
                    max_days_in_advance: Some(0),
                    require_admin_approval: true,
                }
                .into(),
            )
            .await
            .unwrap();

        let too_far = chrono::Utc::now().date_naive().succ_opt().unwrap();

        let result = service
            .create_temporary_lock(&user, too_far.into(), time_id, room_id)
            .await;

        assert!(matches!(
            result,
            Err(AppError::TemporaryLockDateTooFarInFuture)
        ));
    }
}
