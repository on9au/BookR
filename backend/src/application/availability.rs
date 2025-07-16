//! Availability service module.

use std::sync::Arc;

use crate::{
    domain,
    error::{AppError, RepoInternalExt},
    infrastructure::{
        repository::{QueryOptions, RoomRepository, TimeSlotRepository},
        services::{
            availability_cache::AvailabilityCacheService,
            availability_query::AvailabilityQueryService,
        },
    },
};

use super::SettingsService;

/// Availability service struct.
#[derive(Debug, Clone)]
pub struct AvailabilityService {
    availability_query_service: Arc<AvailabilityQueryService>,
    availability_cache_service: Arc<AvailabilityCacheService>,
    time_slot_repository: Arc<TimeSlotRepository>,
    room_repository: Arc<RoomRepository>,
    settings_service: SettingsService,
}

impl AvailabilityService {
    /// Creates a new instance of `AvailabilityService`.
    ///
    /// # Arguments
    /// - `availability_query_service` - An instance of `AvailabilityQueryService` wrapped in an `Arc`.
    /// - `availability_cache_service` - An instance of `AvailabilityCacheService` wrapped in an `Arc`.
    /// - `time_slot_repository` - An instance of `TimeSlotRepository` wrapped in an `Arc`.
    /// - `room_repository` - An instance of `RoomRepository` wrapped in an `Arc`.
    /// - `settings_service` - An instance of `SettingsService`.
    ///
    /// # Returns
    /// An instance of `AvailabilityService`.
    pub fn new(
        availability_query_service: impl Into<Arc<AvailabilityQueryService>>,
        availability_cache_service: impl Into<Arc<AvailabilityCacheService>>,
        time_slot_repository: impl Into<Arc<TimeSlotRepository>>,
        room_repository: impl Into<Arc<RoomRepository>>,
        settings_service: SettingsService,
    ) -> Self {
        Self {
            availability_query_service: availability_query_service.into(),
            availability_cache_service: availability_cache_service.into(),
            time_slot_repository: time_slot_repository.into(),
            room_repository: room_repository.into(),
            settings_service,
        }
    }

    /// Get unavailable dates, including out-of-range dates.
    ///
    /// # Returns
    /// A vec of unavailable dates.
    ///
    /// # Errors
    /// Returns an error if the database operation fails. (or on internal error like date overflow)
    // after alpha testing, I realized that the out-of-range dates were not being included
    // to address this, I added the logic to include all dates after `max_days_in_advance` as unavailable
    pub async fn get_unavailable_dates_in_range(
        &self,
        from: chrono::NaiveDate,
        to: chrono::NaiveDate,
    ) -> Result<Vec<chrono::NaiveDate>, AppError> {
        let today = chrono::Utc::now().date_naive();
        let max_days = self.settings_service.get().await?.max_days_in_advance;
        let max_allowed = max_days.and_then(|d| {
            #[allow(clippy::cast_sign_loss)]
            today.checked_add_days(chrono::Days::new(d as u64))
        });

        // 1: collect truly "blocked" dates in the valid range
        let valid_range_end = max_allowed.unwrap_or(to);
        let blocked_start = std::cmp::max(from, today);
        let blocked_end = std::cmp::min(to, valid_range_end);

        let mut unavailable = if blocked_start <= blocked_end {
            self.availability_cache_service
                .get_fully_blocked_dates(blocked_start, blocked_end)
                .await
                .map_repo_internal()?
        } else {
            vec![]
        };

        // 2: add all dates after max_days_in_advance as unavailable
        if let Some(max_end) = max_allowed {
            let mut date = max_end.succ_opt().unwrap_or(max_end);
            while date <= to {
                unavailable.push(date);
                date = date
                    .succ_opt()
                    .ok_or(AppError::Internal("Date overflow".into()))?;
            }
        }

        Ok(unavailable)
    }

    /// Gets available time slots for a specific date.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve available time slots.
    ///
    /// # Returns
    /// A vec mapping each available time slot to a boolean indicating its availability status.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_available_time_slots(
        &self,
        date: chrono::NaiveDate,
    ) -> Result<Vec<(domain::TimeSlot, domain::AvailabilityStatus)>, AppError> {
        // Get available time slots from the query service.
        let available_time_slots: Vec<domain::TimeSlot> = self
            .availability_query_service
            .get_available_time_slots(date)
            .await
            .map_repo_internal()?
            .into_iter()
            .map(Into::into)
            .collect();

        // Get all available time slots mapped to their availability status.
        let available_time_slots_map: Vec<(domain::TimeSlot, domain::AvailabilityStatus)> = self
            .time_slot_repository
            .get_all(QueryOptions::new()) // Get all time slots
            .await
            .map_repo_internal()?
            .into_iter()
            .map(|time_slot| {
                // Convert to domain type
                let time_slot: domain::TimeSlot = time_slot.into();

                // Check if the time slot is available
                let is_available =
                    if available_time_slots.contains(&time_slot) && time_slot.student_bookable {
                        domain::AvailabilityStatus::Available
                    } else {
                        domain::AvailabilityStatus::Unavailable
                    };

                (time_slot, is_available)
            })
            .collect();

        Ok(available_time_slots_map)
    }

    /// Gets available rooms for a specific date and time slot.
    ///
    /// # Arguments
    /// - `date` - The date for which to retrieve available rooms.
    /// - `time_slot` - The time slot ID for which to retrieve available rooms.
    ///
    /// # Returns
    /// A vec mapping each available room to a boolean indicating its availability status.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_available_rooms(
        &self,
        date: chrono::NaiveDate,
        time_slot: domain::TimeId,
    ) -> Result<Vec<(domain::Room, domain::AvailabilityStatus)>, AppError> {
        // Get available rooms from the query service.
        let available_rooms: Vec<domain::Room> = self
            .availability_query_service
            .get_available_rooms(date, time_slot.into())
            .await
            .map_repo_internal()?
            .into_iter()
            .map(Into::into)
            .collect();

        // Get all rooms mapped to their availability status.
        let available_rooms_map: Vec<(domain::Room, domain::AvailabilityStatus)> = self
            .room_repository
            .get_all(QueryOptions::new()) // Get all rooms
            .await
            .map_repo_internal()?
            .into_iter()
            .map(|room| {
                // Convert to domain type
                let room: domain::Room = room.into();

                // Check if the room is available
                let is_available = if available_rooms.contains(&room) {
                    domain::AvailabilityStatus::Available
                } else {
                    domain::AvailabilityStatus::Unavailable
                };

                (room, is_available)
            })
            .collect();
        Ok(available_rooms_map)
    }
}
