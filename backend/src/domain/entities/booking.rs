//! Booking entity definition.

use chrono::{DateTime, Utc};

use crate::{
    domain::{BookingDate, BookingDetails, BookingId, BookingStatus, RoomId, TimeId, UserId},
    error::BookingError,
};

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
        if self.status != BookingStatus::Approved && self.status != BookingStatus::Pending {
            return Err(BookingError::InvalidStatusTransaction);
        }
        self.status = BookingStatus::Cancelled;
        Ok(())
    }
}
