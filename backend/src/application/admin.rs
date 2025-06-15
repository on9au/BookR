//! Admin service module.

use std::sync::Arc;

use crate::{
    domain::{self, BookingId},
    error::AdminServiceError,
    infrastructure::repository::{
        BookingRepository, ConditionRepository, QueryOptions, RoomRepository, TimeSlotRepository,
    },
};

/// Admin service struct.
#[derive(Debug, Clone)]
#[allow(clippy::struct_field_names)]
pub struct AdminService {
    booking_repo: Arc<BookingRepository>,
    room_repo: Arc<RoomRepository>,
    time_slot_repo: Arc<TimeSlotRepository>,
    condition_repo: Arc<ConditionRepository>,
}

impl AdminService {
    /// Creates a new instance of `AdminService`.
    ///
    /// # Arguments
    /// - `booking_repo` - An instance of `BookingRepository` wrapped in an `Arc`.
    /// - `room_repo` - An instance of `RoomRepository` wrapped in an `Arc`.
    /// - `time_slot_repo` - An instance of `TimeSlotRepository` wrapped in an `Arc`.
    /// - `condition_repo` - An instance of `ConditionRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `AdminService`.
    pub fn new(
        booking_repo: impl Into<Arc<BookingRepository>>,
        room_repo: impl Into<Arc<RoomRepository>>,
        time_slot_repo: impl Into<Arc<TimeSlotRepository>>,
        condition_repo: impl Into<Arc<ConditionRepository>>,
    ) -> Self {
        Self {
            booking_repo: booking_repo.into(),
            room_repo: room_repo.into(),
            time_slot_repo: time_slot_repo.into(),
            condition_repo: condition_repo.into(),
        }
    }

    // --- Booking Management ---

    /// Force cancel a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to cancel.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the cancellation fails.
    pub async fn force_cancel_booking(
        &self,
        booking_id: BookingId,
    ) -> Result<(), AdminServiceError> {
        // Get the booking by ID
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.cancel()?;

        Ok(())
    }

    /// Approve a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to approve.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the approval fails.
    pub async fn approve_booking(&self, booking_id: BookingId) -> Result<(), AdminServiceError> {
        // Get the booking by ID
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.approve()?;

        Ok(())
    }

    /// Reject a booking.
    ///
    /// # Arguments
    /// - `booking_id` - The ID of the booking to reject.
    ///
    /// # Errors
    /// Returns an error if the booking cannot be found or if the rejection fails.
    pub async fn reject_booking(&self, booking_id: BookingId) -> Result<(), AdminServiceError> {
        // Get the booking by ID
        let mut booking: domain::Booking = self
            .booking_repo
            .get_by_id(booking_id.into())
            .await?
            .ok_or(AdminServiceError::BookingNotFound(booking_id))?
            .into();

        booking.reject()?;

        Ok(())
    }

    /// Create an admin blockout
    ///
    /// # Arguments
    /// - `admin_id` - The ID of the admin creating the blockout
    /// - `date` - The date of the blockout
    /// - `time_id` - The time slot ID of the blockout
    /// - `room_id` - The ID of the room to block out
    /// - `details` - Details of the blockout
    ///
    /// # Returns
    /// The ID of the created blockout.
    ///
    /// # Errors
    /// Returns an error if the blockout cannot be created, such as if the room or time slot does
    /// not exist.
    pub async fn create_admin_blockout(
        &self,
        admin_id: domain::UserId,
        date: domain::BookingDate,
        time_id: domain::TimeId,
        room_id: domain::RoomId,
        details: domain::BookingDetailsAdminBlockout,
    ) -> Result<domain::BookingId, AdminServiceError> {
        let blockout =
            domain::CreateBooking::new_admin_blockout(admin_id, room_id, date, time_id, details);

        let id: domain::BookingId = self.booking_repo.insert(blockout.into()).await?.into();

        Ok(id)
    }

    /// Get all bookings
    ///
    /// # Returns
    /// A vec of all bookings.
    ///
    /// # Errors
    /// Returns an error if the bookings cannot be retrieved from the repository.
    pub async fn get_all_bookings(&self) -> Result<Vec<domain::Booking>, AdminServiceError> {
        let bookings = self.booking_repo.get_all(QueryOptions::new()).await?;
        Ok(bookings.into_iter().map(Into::into).collect())
    }

    // --- Room Management ---

    /// Create a new room.
    ///
    /// # Arguments
    /// - `name` - The name of the room.
    ///
    /// # Returns
    /// The ID of the created room.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_room(&self, name: String) -> Result<domain::RoomId, AdminServiceError> {
        // Create a new room instance
        let room = domain::CreateRoom { id: None, name };

        // Insert the room into the repository
        let id: domain::RoomId = self.room_repo.insert(room.into()).await?.into();
        Ok(id)
    }

    /// Delete a room by its ID.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to delete.
    ///
    /// # Errors
    /// Returns an error if the room cannot be found or if the deletion fails.
    pub async fn delete_room(&self, room_id: domain::RoomId) -> Result<(), AdminServiceError> {
        // Attempt to delete the room by ID
        self.room_repo.delete(room_id.into()).await?;
        Ok(())
    }

    // --- Time Slot Management ---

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
    ) -> Result<domain::TimeId, AdminServiceError> {
        // Create a new time slot instance
        let time_slot = domain::CreateTimeSlot {
            id: None,
            name,
            start_time,
            end_time,
            student_bookable,
        };
        // Insert the time slot into the repository
        let id: domain::TimeId = self.time_slot_repo.insert(time_slot.into()).await?.into();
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
        time_id: domain::TimeId,
        student_bookable: bool,
    ) -> Result<(), AdminServiceError> {
        // Get the time slot by ID
        let mut time_slot: domain::TimeSlot = self
            .time_slot_repo
            .get_by_id(time_id.into())
            .await?
            .ok_or(AdminServiceError::TimeSlotNotFound(time_id))?
            .into();

        // Update the student bookable status
        time_slot.student_bookable = student_bookable;

        // Save the updated time slot back to the repository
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
    pub async fn delete_time_slot(&self, time_id: domain::TimeId) -> Result<(), AdminServiceError> {
        // Attempt to delete the time slot by ID
        self.time_slot_repo.delete(time_id.into()).await?;
        Ok(())
    }

    // --- Condition Management ---

    /// Create a new condition.
    ///
    /// # Arguments
    /// - `description` - The description of the condition.
    ///
    /// # Returns
    /// The ID of the created condition.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_condition(
        &self,
        description: String,
    ) -> Result<domain::ConditionId, AdminServiceError> {
        // Create a new condition instance
        let condition = domain::CreateCondition {
            id: None,
            description,
        };

        // Insert the condition into the repository
        let id: domain::ConditionId = self.condition_repo.insert(condition.into()).await?.into();
        Ok(id)
    }

    /// Delete a condition by its ID.
    ///
    /// # Arguments
    /// - `condition_id` - The ID of the condition to delete.
    ///
    /// # Errors
    /// Returns an error if the condition cannot be found or if the deletion fails.
    pub async fn delete_condition(
        &self,
        condition_id: domain::ConditionId,
    ) -> Result<(), AdminServiceError> {
        // Attempt to delete the condition by ID
        self.condition_repo.delete(condition_id.into()).await?;
        Ok(())
    }
}
