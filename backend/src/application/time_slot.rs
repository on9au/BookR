//! Time slot service module.

use std::{collections::HashMap, sync::Arc};

use crate::{
    domain,
    error::TimeSlotServiceError,
    infrastructure::repository::{QueryOptions, TimeSlotRepository},
};

/// Time slot service struct.
#[derive(Debug, Clone)]
pub struct TimeSlotService {
    time_slot_repository: Arc<TimeSlotRepository>,
}

impl TimeSlotService {
    /// Creates a new instance of `TimeSlotService`.
    ///
    /// # Arguments
    /// - `time_slot_repository` - An instance of `TimeSlotRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `TimeSlotService`.
    pub fn new(time_slot_repository: impl Into<Arc<TimeSlotRepository>>) -> Self {
        Self {
            time_slot_repository: time_slot_repository.into(),
        }
    }

    /// Get all time slots.
    ///
    /// # Returns
    /// A vec of all time slots.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_time_slots(&self) -> Result<Vec<domain::TimeSlot>, TimeSlotServiceError> {
        Ok(self
            .time_slot_repository
            .get_all(QueryOptions::default())
            .await?
            .into_iter()
            .map(Into::into)
            .collect())
    }

    /// Get a time slot by its ID.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to retrieve.
    ///
    /// # Returns
    /// An instance of `TimeSlot` if found.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_time_slot_by_id(
        &self,
        time_id: domain::TimeId,
    ) -> Result<Option<domain::TimeSlot>, TimeSlotServiceError> {
        Ok(self
            .time_slot_repository
            .get_by_id(time_id.into())
            .await?
            .map(Into::into))
    }

    /// Get a map of tome slot IDs to time slots for a list of time slot IDs.
    ///
    /// # Note
    /// If IDs are not found, they will not be included in the returned map.
    ///
    /// # Arguments
    /// - `time_ids` - A slice of time slot IDs to retrieve.
    ///
    /// # Returns
    /// A map of time slot IDs to time slots.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_time_slots_by_ids(
        &self,
        room_ids: &[domain::TimeId],
    ) -> Result<HashMap<domain::TimeId, domain::TimeSlot>, TimeSlotServiceError> {
        let time_ids: Vec<i64> = room_ids.iter().map(Into::into).collect();

        let time_slots = self
            .time_slot_repository
            .get_map_by_ids(&time_ids)
            .await?
            .into_iter()
            .map(|(id, time_slot)| (id.into(), time_slot.into()))
            .collect();

        Ok(time_slots)
    }
}
