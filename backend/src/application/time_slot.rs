//! Time slot service module.

use std::{collections::HashMap, sync::Arc};

use crate::{
    domain,
    error::{AppError, RepoInternalExt, RepoOptionExt, RepoResultExt},
    infrastructure::repository::{QueryOptions, TimeSlotRepository},
};

/// Time slot service struct.
#[derive(Debug, Clone)]
pub struct TimeSlotService {
    time_slot_repo: Arc<TimeSlotRepository>,
}

impl TimeSlotService {
    /// Creates a new instance of `TimeSlotService`.
    ///
    /// # Arguments
    /// - `time_slot_repo` - An instance of `TimeSlotRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `TimeSlotService`.
    pub fn new(time_slot_repo: impl Into<Arc<TimeSlotRepository>>) -> Self {
        Self {
            time_slot_repo: time_slot_repo.into(),
        }
    }

    /// Get all time slots.
    ///
    /// # Returns
    /// A vec of all time slots.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_time_slots(&self) -> Result<Vec<domain::TimeSlot>, AppError> {
        Ok(self
            .time_slot_repo
            .get_all(QueryOptions::default())
            .await
            .map_repo_internal()?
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
    ) -> Result<domain::TimeSlot, AppError> {
        Ok(self
            .time_slot_repo
            .get_by_id(time_id.into())
            .await
            .map_repo_none(AppError::TimeSlotNotFound)?
            .into())
    }

    /// Get a time slot by its ID, including deleted time slots.
    ///
    /// # Arguments
    /// - `time_id` - The ID of the time slot to retrieve.
    ///
    /// # Returns
    /// An instance of `TimeSlot` if found, including deleted time slots.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_time_slot_by_id_including_deleted(
        &self,
        time_id: domain::TimeId,
    ) -> Result<domain::TimeSlot, AppError> {
        Ok(self
            .time_slot_repo
            .get_by_id_including_deleted(time_id.into())
            .await
            .map_repo_none(AppError::TimeSlotNotFound)?
            .into())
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
    ) -> Result<HashMap<domain::TimeId, domain::TimeSlot>, AppError> {
        let time_ids: Vec<i64> = room_ids.iter().map(Into::into).collect();

        let time_slots = self
            .time_slot_repo
            .get_map_by_ids(&time_ids)
            .await
            .map_repo_internal()?
            .into_iter()
            .map(|(id, time_slot)| (id.into(), time_slot.into()))
            .collect();

        Ok(time_slots)
    }

    /// Get a map of tome slot IDs to time slots for a list of time slot IDs, including deleted time slots.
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
    pub async fn get_time_slots_by_ids_including_deleted(
        &self,
        room_ids: &[domain::TimeId],
    ) -> Result<HashMap<domain::TimeId, domain::TimeSlot>, AppError> {
        let time_ids: Vec<i64> = room_ids.iter().map(Into::into).collect();

        let time_slots = self
            .time_slot_repo
            .get_map_by_ids_including_deleted(&time_ids)
            .await
            .map_repo_internal()?
            .into_iter()
            .map(|(id, time_slot)| (id.into(), time_slot.into()))
            .collect();

        Ok(time_slots)
    }

    /// Create a new time slot.
    ///
    /// # Arguments
    /// - `user` - The user creating the time slot.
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
        user: &domain::User,
        name: String,
        start_time: chrono::NaiveTime,
        end_time: chrono::NaiveTime,
        student_bookable: bool,
    ) -> Result<domain::TimeId, AppError> {
        user.require_admin()?;

        let time_slot = domain::CreateTimeSlot {
            id: None,
            name,
            start_time,
            end_time,
            student_bookable,
        };
        let id = self
            .time_slot_repo
            .insert(time_slot.into())
            .await
            .map_repo_internal()?
            .into();
        Ok(id)
    }

    /// Change the student bookable status of a time slot.
    ///
    /// # Arguments
    /// - `user` - The user requesting the change (must be an admin).
    /// - `time_id` - The ID of the time slot to update.
    /// - `student_bookable` - The new bookable status for the time slot.
    ///
    /// # Errors
    /// Returns an error if the time slot cannot be found or if the update fails.
    pub async fn change_student_bookable_status(
        &self,
        user: &domain::User,
        time_id: domain::TimeId,
        student_bookable: bool,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        // Retrieve the time slot by ID.
        let mut time_slot: domain::TimeSlot = self
            .time_slot_repo
            .get_by_id(time_id.into())
            .await
            .map_repo_none(AppError::TimeSlotNotFound)?
            .into();

        // Update the student bookable status.
        time_slot.student_bookable = student_bookable;

        // Save the updated time slot.
        self.time_slot_repo
            .save(time_slot.into())
            .await
            .map_repo(AppError::TimeSlotNotFound)?;

        Ok(())
    }

    /// Delete a time slot by its ID.
    ///
    /// # Arguments
    /// - `user` - The user requesting the deletion (must be an admin).
    /// - `time_id` - The ID of the time slot to delete.
    ///
    /// # Errors
    /// Returns an error if the time slot cannot be found or if the deletion fails.
    pub async fn delete_time_slot(
        &self,
        user: &domain::User,
        time_id: domain::TimeId,
    ) -> Result<(), AppError> {
        user.require_admin()?;

        self.time_slot_repo
            .delete(time_id.into())
            .await
            .map_repo(AppError::TimeSlotNotFound)?;

        Ok(())
    }
}
