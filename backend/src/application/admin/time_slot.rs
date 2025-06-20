//! Time Slot Admin Service module.

use crate::{
    domain::{self, TimeId},
    error::AdminServiceError,
    infrastructure::repository::TimeSlotRepository,
};
use std::sync::Arc;

/// Time Slot Admin Service struct.
#[derive(Debug, Clone)]
pub struct TimeSlotAdminService {
    time_slot_repo: Arc<TimeSlotRepository>,
}

impl TimeSlotAdminService {
    /// Creates a new instance of `TimeSlotAdminService`.
    ///
    /// # Arguments
    /// - `time_slot_repo` - An instance of `TimeSlotRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `TimeSlotAdminService`.
    pub fn new(time_slot_repo: impl Into<Arc<TimeSlotRepository>>) -> Self {
        Self {
            time_slot_repo: time_slot_repo.into(),
        }
    }

    /// Create a new time slot.
    ///
    /// # Arguments
    /// - `name` - The name of the time slot.
    /// - `start_time` - The start time of the time slot.
    /// - `end_time` - The end time of the time slot.
    /// - `student_bookable` - Whether the time slot is bookable by students.
    ///
    /// # Returns
    /// The ID of the created time slot.
    ///
    /// # Errors
    /// Returns an error if the database operation fails or if the time slot is invalid.
    pub async fn create_time_slot(
        &self,
        name: String,
        start_time: chrono::NaiveTime,
        end_time: chrono::NaiveTime,
        student_bookable: bool,
    ) -> Result<TimeId, AdminServiceError> {
        let time_slot = domain::CreateTimeSlot {
            id: None,
            name,
            start_time,
            end_time,
            student_bookable,
        };
        let id = self.time_slot_repo.insert(time_slot.into()).await?.into();
        Ok(id)
    }

    /// Change the student bookable status of a time slot.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to update.
    /// - `student_bookable` - The new bookable status for the time slot.
    ///
    /// # Errors
    /// Returns an error if the time slot cannot be found or if the update fails.
    pub async fn change_student_bookable_status(
        &self,
        time_id: TimeId,
        student_bookable: bool,
    ) -> Result<(), AdminServiceError> {
        let mut time_slot: domain::TimeSlot = self
            .time_slot_repo
            .get_by_id(time_id.into())
            .await?
            .ok_or(AdminServiceError::TimeSlotNotFound(time_id))?
            .into();

        time_slot.student_bookable = student_bookable;
        self.time_slot_repo.save(time_slot.into()).await?;
        Ok(())
    }

    /// Delete a time slot by its ID.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to delete.
    ///
    /// # Errors
    /// Returns an error if the time slot cannot be found or if the deletion fails.
    pub async fn delete_time_slot(&self, time_id: TimeId) -> Result<(), AdminServiceError> {
        self.time_slot_repo.delete(time_id.into()).await?;
        Ok(())
    }
}
