//! Booking entity definition.

use chrono::{DateTime, Utc};

use crate::{
    domain::{
        BookingDate, BookingDetails, BookingDetailsAdminBlockout, BookingDetailsStudent, BookingId,
        BookingStatus, RoomId, TimeId, UserId,
    },
    error::BookingError,
};

use super::TemporaryLock;

type Result<T> = std::result::Result<T, BookingError>;

/// Booking Entity
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booking {
    /// Unique identifier for the booking as an integer
    pub id: BookingId,
    /// The ID of the user who made the booking
    pub user_id: UserId,
    /// The ID of the room being booked
    pub room_id: RoomId,
    /// The date of the booking
    pub date: BookingDate,
    /// The ID of the time slot being booked
    pub time_id: TimeId,
    /// The status of the booking
    pub status: BookingStatus,
    /// The details of the booking
    pub details: BookingDetails,
    /// Created at timestamp
    /// You do not need to set this field when updating a booking.
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    /// You do not need to set this field when updating a booking.
    pub updated_at: DateTime<Utc>,
}

/// Create Booking Entity
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateBooking {
    /// Unique identifier for the booking as an integer
    pub id: Option<BookingId>,
    /// The ID of the user who made the booking
    pub user_id: UserId,
    /// The ID of the room being booked
    pub room_id: RoomId,
    /// The date of the booking
    pub date: BookingDate,
    /// The ID of the time slot being booked
    pub time_id: TimeId,
    /// The status of the booking
    pub status: BookingStatus,
    /// The details of the booking
    pub details: BookingDetails,
}

impl Booking {
    /// Approve the booking.
    ///
    /// # Errors
    /// If the booking is not in a pending state, an error of type `BookingError::InvalidStatusTransaction` will be returned.
    pub fn approve(&mut self) -> Result<()> {
        // Check if the current status is pending
        if self.status != BookingStatus::Pending {
            return Err(BookingError::InvalidStatusTransaction);
        }

        self.status = BookingStatus::Approved;
        Ok(())
    }

    /// Reject the booking.
    ///
    /// # Errors
    /// If the booking is not in a pending state, an error of type `BookingError::InvalidStatusTransaction` will be returned.
    pub fn reject(&mut self) -> Result<()> {
        // Check if the current status is pending
        if self.status != BookingStatus::Pending {
            return Err(BookingError::InvalidStatusTransaction);
        }
        self.status = BookingStatus::Rejected;
        Ok(())
    }

    /// Cancel the booking.
    ///
    /// # Errors
    /// If the booking is not in an approved or pending state, an error of type `BookingError::InvalidStatusTransaction` will be returned.
    pub fn cancel(&mut self) -> Result<()> {
        // Check if the current status is approved or pending
        if self.status != BookingStatus::Approved
            && self.status != BookingStatus::Pending
            && self.status != BookingStatus::AdminBlockout
        {
            return Err(BookingError::InvalidStatusTransaction);
        }
        self.status = BookingStatus::Cancelled;
        Ok(())
    }

    /// Is the booking active (pending, approved, or an admin blockout)?
    ///
    /// # Returns
    /// `true` if the booking is in a pending, approved, or admin blockout state, `false` otherwise.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        matches!(
            self.status,
            BookingStatus::Pending | BookingStatus::Approved | BookingStatus::AdminBlockout
        )
    }

    /// Is the booking in the past?
    ///
    /// # Returns
    /// `true` if the booking date is in the past, `false` otherwise.
    #[must_use]
    pub fn is_past(&self) -> bool {
        self.date.is_past()
    }

    /// Is the booking today?
    ///
    /// # Returns
    /// `true` if the booking date is today, `false` otherwise.
    #[must_use]
    pub fn is_today(&self) -> bool {
        self.date.is_today()
    }
}

impl CreateBooking {
    /// Create a new Admin Blockout Booking.
    ///
    /// # Arguments
    /// - `admin_id` - The ID of the admin user creating the blockout.
    /// - `room_id` - The ID of the room being blocked out.
    /// - `date` - The date of the blockout.
    /// - `time_id` - The ID of the time slot being blocked out.
    /// - `details` - The Admin Blockout details to be associated with the booking.
    ///
    /// # Returns
    /// A `CreateBooking` struct representing the booking created from the Admin Blockout details.
    #[must_use]
    pub fn new_admin_blockout(
        admin_id: UserId,
        room_id: RoomId,
        date: BookingDate,
        time_id: TimeId,
        details: BookingDetailsAdminBlockout,
    ) -> Self {
        Self {
            id: None,                             // Booking ID will be generated by the database
            user_id: admin_id,                    // Default user ID for admin blockouts
            room_id,                              // Default room ID for admin blockouts
            date,                                 // Default date for admin blockouts
            time_id,                              // Default time ID for admin blockouts
            status: BookingStatus::AdminBlockout, // Default status for admin blockouts
            details: details.into(), // Convert Admin Blockout details to BookingDetails
        }
    }

    /// Create a new Student Booking from a temporary lock.
    ///
    /// You can also use [`TemporaryLock::into_booking`]
    /// to create a booking from a temporary lock.
    ///
    /// # Arguments
    /// - `temporary_lock` - The temporary lock to create the booking from.
    /// - `details` - The Student Booking Details to be associated with the booking. Enforces that the booking is created with student details.
    ///
    /// # Returns
    /// A `CreateBooking` struct representing the booking created from the temporary lock.
    #[must_use]
    pub fn new_student_booking(
        temporary_lock: TemporaryLock,
        details: BookingDetailsStudent,
    ) -> Self {
        Self {
            id: None, // Booking ID will be generated by the database
            user_id: temporary_lock.user_id,
            room_id: temporary_lock.room_id,
            date: temporary_lock.date,
            time_id: temporary_lock.time_id,
            status: BookingStatus::Pending, // Default status for new bookings
            details: details.into(),
        }
    }
}
