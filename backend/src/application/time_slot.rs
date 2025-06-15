//! Time slot service module.

use std::sync::Arc;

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
}
