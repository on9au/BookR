//! Availability service module.

use std::sync::Arc;

use crate::{
    domain,
    error::AvailabilityServiceError,
    infrastructure::{
        query_service::availability::AvailabilityQueryService,
        repository::{QueryOptions, RoomRepository, TimeSlotRepository},
    },
};

use super::SettingsService;

/// Availability service struct.
#[derive(Debug, Clone)]
pub struct AvailabilityService {
    availability_query_service: Arc<AvailabilityQueryService>,
    time_slot_repository: Arc<TimeSlotRepository>,
    room_repository: Arc<RoomRepository>,
    settings_service: SettingsService,
}

impl AvailabilityService {
    /// Creates a new instance of `AvailabilityService`.
    ///
    /// # Arguments
    /// - `availability_query_service` - An instance of `AvailabilityQueryService` wrapped in an `Arc`.
    /// - `time_slot_repository` - An instance of `TimeSlotRepository` wrapped in an `Arc`.
    /// - `room_repository` - An instance of `RoomRepository` wrapped in an `Arc`.
    /// - `settings_service` - An instance of `SettingsService`.
    ///
    /// # Returns
    /// An instance of `AvailabilityService`.
    pub fn new(
        availability_query_service: impl Into<Arc<AvailabilityQueryService>>,
        time_slot_repository: impl Into<Arc<TimeSlotRepository>>,
        room_repository: impl Into<Arc<RoomRepository>>,
        settings_service: SettingsService,
    ) -> Self {
        Self {
            availability_query_service: availability_query_service.into(),
            time_slot_repository: time_slot_repository.into(),
            room_repository: room_repository.into(),
            settings_service,
        }
    }

    /// Get unavailable dates up to max days in advance from settings or default to 30 days.
    ///
    /// # Returns
    /// A vec of unavailable dates.
    ///
    /// # Errors
    /// Returns an error if the database operation fails. (or on internal error like date overflow)
    pub async fn get_unavailable_dates_in_range(
        &self,
        from: chrono::NaiveDate,
        to: chrono::NaiveDate,
    ) -> Result<Vec<chrono::NaiveDate>, AvailabilityServiceError> {
        let max_days = self.settings_service.get().await?.max_days_in_advance;

        let mut unavailable_dates = Vec::new();
        let mut date = from;

        let today = chrono::Utc::now().date_naive();

        // If there are max_days set in settings, clamp the range to today + max_days.
        if let Some(max_days) = max_days {
            let max_allowed = today + chrono::Duration::days(max_days);

            let to_clamped = std::cmp::min(to, max_allowed);
            let from_clamped = std::cmp::max(from, today);

            if from_clamped > to_clamped {
                return Ok(vec![]); // no days in valid range
            }

            let mut date = from_clamped;

            while date <= to_clamped {
                if !self.is_date_available(date).await? {
                    unavailable_dates.push(date);
                }
                date = date.succ_opt().ok_or(AvailabilityServiceError::Internal)?;
            }
        } else {
            // Else, check all dates in the range from `from` to `to`.
            while date <= to {
                if !self.is_date_available(date).await? {
                    unavailable_dates.push(date);
                }
                date = date.succ_opt().ok_or(AvailabilityServiceError::Internal)?;
            }
        }

        Ok(unavailable_dates)
    }

    /// Is the date available?
    ///
    /// # Arguments
    /// - `date` - The date to check for availability.
    ///
    /// # Returns
    /// A boolean indicating whether the date is available.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    async fn is_date_available(
        &self,
        date: chrono::NaiveDate,
    ) -> Result<bool, AvailabilityServiceError> {
        // Get available time slots from the query service.
        let available_time_slots = self
            .availability_query_service
            .get_available_time_slots(date)
            .await?;

        Ok(!available_time_slots.is_empty())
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
    ) -> Result<Vec<(domain::TimeSlot, domain::AvailabilityStatus)>, AvailabilityServiceError> {
        // Get available time slots from the query service.
        let available_time_slots: Vec<domain::TimeSlot> = self
            .availability_query_service
            .get_available_time_slots(date)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        // Get all available time slots mapped to their availability status.
        let available_time_slots_map: Vec<(domain::TimeSlot, domain::AvailabilityStatus)> = self
            .time_slot_repository
            .get_all(QueryOptions::new()) // Get all time slots
            .await?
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
    ) -> Result<Vec<(domain::Room, domain::AvailabilityStatus)>, AvailabilityServiceError> {
        // Get available rooms from the query service.
        let available_rooms: Vec<domain::Room> = self
            .availability_query_service
            .get_available_rooms(date, time_slot.into())
            .await?
            .into_iter()
            .map(Into::into)
            .collect();

        // Get all rooms mapped to their availability status.
        let available_rooms_map: Vec<(domain::Room, domain::AvailabilityStatus)> = self
            .room_repository
            .get_all(QueryOptions::new()) // Get all rooms
            .await?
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
