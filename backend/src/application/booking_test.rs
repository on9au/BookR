//! Booking service tests
//!
//! If you are reading this
//!
//! I am sorry
//!
//! i wrote this at like 3am

use crate::{
    application::{BookingService, TemporaryLockService},
    domain::{
        self, AuthRegister, BookingDetailsStudent, CreateRoom, CreateTimeSlot, RoomId, TimeId,
    },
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
use sqlx::PgPool;

use super::SettingsService;

/// Setup dependencies for tests
async fn setup_dependencies(pool: &PgPool) -> (domain::User, RoomId, TimeId) {
    let availability_query_service = AvailabilityQueryService::new(pool.clone());

    let availability_cache_service =
        AvailabilityCacheService::new(pool.clone(), availability_query_service.clone());

    let settings_repo = SettingsRepository::new(pool.clone());

    let settings_service = SettingsService::new(settings_repo);

    let user_repo = UserRepository::new(pool.clone());
    let room_repo = RoomRepository::new(
        pool.clone(),
        availability_cache_service.clone(),
        settings_service.clone(),
    );
    let time_repo =
        TimeSlotRepository::new(pool.clone(), availability_cache_service, settings_service);

    let register = AuthRegister {
        username: "bookingtestuser".into(),
        name: "Booking Test".into(),
        password: "Test1234!".into(),
    };
    user_repo
        .insert(
            domain::CreateUser::new_unvalidated(
                register.username.clone().into(),
                register.name,
                register.password,
                domain::UserRole::Student,
            )
            .unwrap()
            .into(),
        )
        .await
        .unwrap();
    let user: domain::User = user_repo
        .get_by_id(&register.username)
        .await
        .unwrap()
        .unwrap()
        .into();

    let room = room_repo
        .insert(
            CreateRoom {
                id: None,
                name: "Test Room".into(),
            }
            .into(),
        )
        .await
        .unwrap();

    let time_slot = time_repo
        .insert(
            CreateTimeSlot {
                id: None,
                name: "Test Slot".into(),
                start_time: "09:00:00".parse().unwrap(),
                end_time: "10:00:00".parse().unwrap(),
                student_bookable: true,
            }
            .into(),
        )
        .await
        .unwrap();

    (user, room.into(), time_slot.into())
}

/// Test creating a booking from a temporary lock, then retrieving and cancelling it
#[sqlx::test]
async fn create_booking_from_lock_then_get_and_cancel(pool: PgPool) {
    // init code
    let (user, room_id, time_id) = setup_dependencies(&pool).await;

    let availability_query_service = AvailabilityQueryService::new(pool.clone());

    let availability_cache_service =
        AvailabilityCacheService::new(pool.clone(), availability_query_service.clone());

    let settings_repo = SettingsRepository::new(pool.clone());

    let settings_service = SettingsService::new(settings_repo);
    let lock_repo = TemporaryLockRepository::new(pool.clone(), availability_cache_service.clone());
    let booking_repo = BookingRepository::new(pool.clone(), availability_cache_service);

    let lock_service = TemporaryLockService::new(
        lock_repo.clone(),
        booking_repo.clone(),
        settings_service.clone(),
    );
    let booking_service =
        BookingService::new(booking_repo.clone(), lock_repo, settings_service.clone());

    // begin test

    let date = chrono::Utc::now().date_naive();

    let lock = lock_service
        .create_temporary_lock(&user, date.into(), time_id, room_id)
        .await
        .unwrap();

    let details = BookingDetailsStudent {
        purpose: "teseat".into(),
        attendees: "atendeds".into(),
        requirements: "requireents".into(),
    };

    let booking_id = booking_service
        .create_booking_from_lock(&user, lock.id, details)
        .await
        .unwrap();

    let booking = booking_service
        .get_booking_by_id(&user, booking_id)
        .await
        .unwrap();

    // ensure booking details are correct
    assert_eq!(booking.room_id, room_id);
    assert_eq!(booking.time_id, time_id);
    assert_eq!(booking.user_id, user.id);

    // Cancel the booking
    booking_service
        .cancel_booking(&user, booking_id)
        .await
        .unwrap();

    let cancelled = booking_service
        .get_booking_by_id(&user, booking_id)
        .await
        .unwrap();

    assert_eq!(cancelled.status, domain::BookingStatus::Cancelled);
}

/// Test that a student can create a booking, then cancel it
#[sqlx::test]
async fn admin_can_approve_and_reject_booking(pool: PgPool) {
    // init code
    let (student, room_id, time_id) = setup_dependencies(&pool).await;

    // Create admin
    let admin = {
        let repo = UserRepository::new(pool.clone());
        let create = domain::CreateUser::new_unvalidated(
            "admin".into(),
            "Admin".into(),
            "adminpass",
            domain::UserRole::Admin,
        )
        .unwrap();
        repo.insert(create.into()).await.unwrap();
        repo.get_by_id("admin").await.unwrap().unwrap().into()
    };

    let settings_service = SettingsService::new(SettingsRepository::new(pool.clone()));
    let cache =
        AvailabilityCacheService::new(pool.clone(), AvailabilityQueryService::new(pool.clone()));
    let lock_repo = TemporaryLockRepository::new(pool.clone(), cache.clone());
    let booking_repo = BookingRepository::new(pool.clone(), cache);

    let lock_service = TemporaryLockService::new(
        lock_repo.clone(),
        booking_repo.clone(),
        settings_service.clone(),
    );
    let booking_service = BookingService::new(
        booking_repo.clone(),
        lock_repo.clone(),
        settings_service.clone(),
    );

    // begin test

    let date = chrono::Utc::now().date_naive();

    let lock = lock_service
        .create_temporary_lock(&student, date.into(), time_id, room_id)
        .await
        .unwrap();
    let booking_id = booking_service
        .create_booking_from_lock(
            &student,
            lock.id,
            BookingDetailsStudent {
                purpose: "teseat".into(),
                attendees: "atendeds".into(),
                requirements: "requireents".into(),
            },
        )
        .await
        .unwrap();

    // approve
    booking_service
        .approve_booking(&admin, booking_id)
        .await
        .unwrap();

    let approved = booking_service
        .get_booking_by_id(&admin, booking_id)
        .await
        .unwrap();
    assert_eq!(approved.status, domain::BookingStatus::Approved);

    // we cant reject an approved booking
    booking_service
        .reject_booking(&admin, booking_id)
        .await
        .unwrap_err(); // expected fail

    let rejected = booking_service
        .get_booking_by_id(&admin, booking_id)
        .await
        .unwrap();
    assert_eq!(rejected.status, domain::BookingStatus::Approved);
}

/// Test detecting conflicting bookings
#[sqlx::test]
async fn detect_conflicting_bookings_works(pool: PgPool) {
    // init code
    let (user, room_id, time_id) = setup_dependencies(&pool).await;

    let admin = {
        let repo = UserRepository::new(pool.clone());
        let create = domain::CreateUser::new_unvalidated(
            "admin2".into(),
            "Admin2".into(),
            "adminpass",
            domain::UserRole::Admin,
        )
        .unwrap();
        repo.insert(create.into()).await.unwrap();
        repo.get_by_id("admin2").await.unwrap().unwrap().into()
    };

    let cache =
        AvailabilityCacheService::new(pool.clone(), AvailabilityQueryService::new(pool.clone()));
    let settings_service = SettingsService::new(SettingsRepository::new(pool.clone()));
    let booking_repo = BookingRepository::new(pool.clone(), cache.clone());
    let lock_repo = TemporaryLockRepository::new(pool.clone(), cache);

    let lock_service = TemporaryLockService::new(
        lock_repo.clone(),
        booking_repo.clone(),
        settings_service.clone(),
    );
    let booking_service = BookingService::new(
        booking_repo.clone(),
        lock_repo.clone(),
        settings_service.clone(),
    );

    // begin test

    let date = chrono::Utc::now().date_naive();

    let lock = lock_service
        .create_temporary_lock(&user, date.into(), time_id, room_id)
        .await
        .unwrap();

    // Create a booking from the lock
    booking_service
        .create_booking_from_lock(
            &user,
            lock.id,
            BookingDetailsStudent {
                purpose: "teseat".into(),
                attendees: "atendeds".into(),
                requirements: "requireents".into(),
            },
        )
        .await
        .unwrap();

    // Create a blockout that conflicts with the booking
    let command = domain::BlockoutSeriesCommand {
        date: date.into(),
        time_id,
        room_id,
        reason: domain::BookingDetailsAdminBlockout {
            reason: "test conflict".into(),
        },
        recurrence: domain::BlockoutRecurrence::None,
    };

    // Detect conflicts
    let conflicts = booking_service
        .detect_conflicting_bookings(&admin, command)
        .await
        .unwrap();
    assert_eq!(conflicts.len(), 1);
}

/// Test creating an admin blockout and a series of blockouts
#[sqlx::test]
async fn create_admin_blockout_and_series(pool: PgPool) {
    // init code
    let (_, room_id, time_id) = setup_dependencies(&pool).await;

    let admin = {
        let repo = UserRepository::new(pool.clone());
        let create = domain::CreateUser::new_unvalidated(
            "admin3".into(),
            "Admin3".into(),
            "adminpass",
            domain::UserRole::Admin,
        )
        .unwrap();
        repo.insert(create.into()).await.unwrap();
        repo.get_by_id("admin3").await.unwrap().unwrap().into()
    };

    let settings_service = SettingsService::new(SettingsRepository::new(pool.clone()));
    let cache =
        AvailabilityCacheService::new(pool.clone(), AvailabilityQueryService::new(pool.clone()));
    let lock_repo = TemporaryLockRepository::new(pool.clone(), cache.clone());
    let booking_repo = BookingRepository::new(pool.clone(), cache.clone());

    let booking_service = BookingService::new(
        booking_repo.clone(),
        lock_repo.clone(),
        settings_service.clone(),
    );

    // begin test

    let today = chrono::Utc::now().date_naive();

    // Single blockout
    let id = booking_service
        .create_admin_blockout(
            &admin,
            today.into(),
            time_id,
            room_id,
            domain::BookingDetailsAdminBlockout {
                reason: "Test Block".into(),
            },
        )
        .await
        .unwrap();

    let booking = booking_service.get_booking_by_id(&admin, id).await.unwrap();
    assert_eq!(booking.status, domain::BookingStatus::AdminBlockout);

    // Daily blockout
    let command = domain::BlockoutSeriesCommand {
        date: today.into(),
        recurrence: domain::BlockoutRecurrence::Daily {
            end_date: today.succ_opt().unwrap().into(),
            interval: 1,
        },
        time_id,
        room_id,
        reason: domain::BookingDetailsAdminBlockout {
            reason: "Series".into(),
        },
    };

    let ids = booking_service
        .create_admin_blockout_series(&admin, command)
        .await
        .unwrap();

    assert_eq!(ids.len(), 2);
}
