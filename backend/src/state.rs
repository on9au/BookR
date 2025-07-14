//! Global shared state for the application.
//!
//! Contains the application state that is shared across all requests.

use std::{ops::Deref, sync::Arc};

use crate::{
    application::{
        AuthService, AvailabilityService, BookingService, ConditionService, RoomService,
        SettingsService, TemporaryLockService, TimeSlotService, UserService,
    },
    infrastructure::{
        repository::{
            BookingRepository, ConditionRepository, RoomRepository, SettingsRepository,
            TemporaryLockRepository, TimeSlotRepository, UserRepository,
        },
        services::{
            availability_cache::AvailabilityCacheService,
            availability_query::AvailabilityQueryService,
        },
    },
};

/// Struct that holds the application-wide state.
/// Passed to handlers via Axum's `Extension`.
///
/// Exists solely to prevent cloning ~128 bytes (64-bit host) every time a handler is called.
///
/// This struct is a wrapper around `Arc<AppContext>` to allow for shared ownership.
///
/// ## Note:
/// You do not need to wrap this in an `Arc` yourself.
#[derive(Debug, Clone)]
pub struct AppState(Arc<AppContext>);

impl AppState {
    /// Create a new instance of `AppState`.
    ///
    /// # Arguments
    /// - `db` - Database connection pool. This can be any type that can be converted into a `sqlx::PgPool`.
    ///
    /// # Returns
    /// An instance of `AppState` containing the provided context.
    pub fn new(db: impl Into<sqlx::PgPool>) -> Self {
        Self(Arc::new(AppContext::new(db)))
    }
}

impl Deref for AppState {
    type Target = AppContext;
    /// Dereference to get the inner `AppContext`.
    ///
    /// This allows you to access the application state directly.
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Inner struct which actually holds the application state.
/// This is wrapped in an `Arc` by [`AppState`] to prevent cloning the entire state.
#[derive(Debug)]
pub struct AppContext {
    // Application Services
    /// Authentication service
    pub auth_service: AuthService,
    /// Availability service
    pub availability_service: AvailabilityService,
    /// Booking service
    pub booking_service: BookingService,
    /// Condition service
    pub condition_service: ConditionService,
    /// Room service
    pub room_service: RoomService,
    /// Settings service (non-admin, getter only)
    pub settings_service: SettingsService,
    /// Temporary Lock service
    pub temporary_lock_service: TemporaryLockService,
    /// Time Slot service
    pub time_slot_service: TimeSlotService,
    /// User service
    pub user_service: UserService,

    // Infra Services
    /// Availability Cache Service
    pub availability_cache_service: AvailabilityCacheService,
    /// Availability Query Service
    pub availability_query_service: AvailabilityQueryService,
}

impl AppContext {
    /// Create a new instance of `AppContext`.
    ///
    /// # Arguments
    /// - `db` - Database connection pool.
    ///
    /// # Returns
    /// An instance of `AppContext` with all services initialized.
    pub fn new(db: impl Into<sqlx::PgPool>) -> Self {
        let db: sqlx::PgPool = db.into();

        // Initialize the settings repo and service
        let settings_repo = SettingsRepository::new(db.clone());
        let settings_service = SettingsService::new(settings_repo);

        // Initialize all the repositories
        let availability_query_service = AvailabilityQueryService::new(db.clone());
        let availability_cache_service =
            AvailabilityCacheService::new(db.clone(), availability_query_service.clone());
        let booking_repo = BookingRepository::new(db.clone(), availability_cache_service.clone());
        let condition_repo = ConditionRepository::new(db.clone());
        let room_repo = RoomRepository::new(
            db.clone(),
            availability_cache_service.clone(),
            settings_service.clone(),
        );
        let temporary_lock_repo =
            TemporaryLockRepository::new(db.clone(), availability_cache_service.clone());
        let time_slot_repo = TimeSlotRepository::new(
            db.clone(),
            availability_cache_service.clone(),
            settings_service.clone(),
        );
        let user_repo = UserRepository::new(db);

        // Initialize all the services
        let auth_service = AuthService::new(user_repo.clone());
        let availability_service = AvailabilityService::new(
            availability_query_service.clone(),
            availability_cache_service.clone(),
            time_slot_repo.clone(),
            room_repo.clone(),
            settings_service.clone(),
        );
        let booking_service = BookingService::new(
            booking_repo.clone(),
            temporary_lock_repo.clone(),
            settings_service.clone(),
        );
        let condition_service = ConditionService::new(condition_repo);
        let room_service = RoomService::new(room_repo);
        let temporary_lock_service =
            TemporaryLockService::new(temporary_lock_repo, booking_repo, settings_service.clone());
        let time_slot_service = TimeSlotService::new(time_slot_repo);
        let user_service = UserService::new(user_repo);

        Self {
            auth_service,
            availability_service,
            booking_service,
            condition_service,
            room_service,
            settings_service,
            temporary_lock_service,
            time_slot_service,
            user_service,
            availability_cache_service,
            availability_query_service,
        }
    }
}
