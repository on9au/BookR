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

/// Admin-facing filters for listing bookings (domain layer),
#[derive(Debug, Clone, Default)]
#[allow(missing_docs)]
pub struct BookingFilters {
    pub user_id: Option<UserId>,
    pub room_id: Option<RoomId>,

    /// Filter by booking date range (the scheduled date of the booking).
    pub date_from: Option<BookingDate>,
    pub date_to: Option<BookingDate>,

    /// Filter by record lifecycle timestamps (auditing / admin use).
    pub created_from: Option<DateTime<Utc>>,
    pub created_to: Option<DateTime<Utc>>,
    pub updated_from: Option<DateTime<Utc>>,
    pub updated_to: Option<DateTime<Utc>>,

    /// Filter by booking status.
    pub status: Option<BookingStatus>,

    /// Free-text search across booking details (purpose/attendees/requirements or admin reason).
    /// Repository layer decides how to implement (e.g., ILIKE on `details::text`,
    /// tsvector over extracted fields, etc.).
    pub details_text_contains: Option<String>,

    /// Optional: restrict to a specific time slot id.
    /// (Useful for admin views scoped to one timeslot grid.)
    pub time_id: Option<TimeId>,
}

/// Sort keys for booking lists (domain layer),
#[derive(Debug, Clone, Copy, Default)]
#[allow(missing_docs)]
pub enum BookingSortKey {
    /// Default for admin/audit pages.
    #[default]
    CreatedAt,

    /// ID sorting, for stable pagination.
    Id,

    /// Useful when reviewing most recently modified records.
    UpdatedAt,

    /// Calendar-oriented sorting.
    Date,

    /// Secondary calendar ordering key.
    TimeId,

    /// Entity identifiers for scoped admin views.
    UserId,
    RoomId,

    /// Business-state oriented view.
    Status,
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        BookingDetails, BookingDetailsAdminBlockout, BookingDetailsStudent, BookingStatus, RoomId,
        UserId,
    };
    use chrono::{TimeZone, Utc};

    /// Creates a dummy booking with the specified status.
    fn dummy_booking(status: BookingStatus) -> Booking {
        Booking {
            id: 1.into(),
            user_id: "test".into(),
            room_id: 1.into(),
            date: BookingDate::from(Utc::now().date_naive()),
            time_id: 1.into(),
            status,
            details: BookingDetails::Student(BookingDetailsStudent {
                purpose: "Test".into(),
                attendees: "Just me".into(),
                requirements: "None".into(),
            }),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn approve_pending_booking_succeeds() {
        let mut booking = dummy_booking(BookingStatus::Pending);
        assert!(booking.approve().is_ok());
        assert_eq!(booking.status, BookingStatus::Approved);
    }

    #[test]
    fn approve_non_pending_booking_fails() {
        let mut booking = dummy_booking(BookingStatus::Rejected);
        assert!(booking.approve().is_err());
    }

    #[test]
    fn reject_pending_booking_succeeds() {
        let mut booking = dummy_booking(BookingStatus::Pending);
        assert!(booking.reject().is_ok());
        assert_eq!(booking.status, BookingStatus::Rejected);
    }

    #[test]
    fn reject_approved_booking_fails() {
        let mut booking = dummy_booking(BookingStatus::Approved);
        assert!(booking.reject().is_err());
    }

    #[test]
    fn cancel_pending_booking_succeeds() {
        let mut booking = dummy_booking(BookingStatus::Pending);
        assert!(booking.cancel().is_ok());
        assert_eq!(booking.status, BookingStatus::Cancelled);
    }

    #[test]
    fn cancel_approved_booking_succeeds() {
        let mut booking = dummy_booking(BookingStatus::Approved);
        assert!(booking.cancel().is_ok());
        assert_eq!(booking.status, BookingStatus::Cancelled);
    }

    #[test]
    fn cancel_rejected_booking_fails() {
        let mut booking = dummy_booking(BookingStatus::Rejected);
        assert!(booking.cancel().is_err());
    }

    #[test]
    fn is_active_pending_returns_true() {
        let booking = dummy_booking(BookingStatus::Pending);
        assert!(booking.is_active());
    }

    #[test]
    fn is_active_cancelled_returns_false() {
        let booking = dummy_booking(BookingStatus::Cancelled);
        assert!(!booking.is_active());
    }

    #[test]
    fn is_today_returns_true_for_today() {
        let today = Utc::now().date_naive();
        let booking = dummy_booking(BookingStatus::Pending);
        assert_eq!(booking.date.value(), today);
        assert!(booking.is_today());
    }

    #[test]
    fn is_past_returns_true_for_old_date() {
        let mut booking = dummy_booking(BookingStatus::Pending);
        booking.date = BookingDate::from(
            Utc.with_ymd_and_hms(2000, 1, 1, 0, 0, 0)
                .unwrap()
                .date_naive(),
        );
        assert!(booking.is_past());
    }

    #[test]
    fn create_admin_blockout_sets_expected_fields() {
        let booking = CreateBooking::new_admin_blockout(
            "test".into(),
            2.into(),
            BookingDate::from(Utc::now().date_naive()),
            5.into(),
            BookingDetailsAdminBlockout {
                reason: "Assembly or smth idk".into(),
            },
        );

        assert_eq!(booking.user_id, UserId::from("test"));
        assert_eq!(booking.room_id, RoomId::from(2));
        assert_eq!(booking.status, BookingStatus::AdminBlockout);
        assert!(matches!(booking.details, BookingDetails::AdminBlockout(_)));
    }

    #[test]
    fn create_student_booking_from_temp_lock() {
        let lock = TemporaryLock {
            id: 1.into(),
            user_id: "test".into(),
            room_id: 2.into(),
            time_id: 4.into(),
            date: BookingDate::from(Utc::now().date_naive()),
            created_at: Utc::now(),
            expires_at: Utc::now().into(),
        };

        let booking = CreateBooking::new_student_booking(
            lock.clone(),
            BookingDetailsStudent {
                purpose: "Practice".into(),
                attendees: "Me and my mates".into(),
                requirements: "None".into(),
            },
        );

        assert_eq!(booking.user_id, lock.user_id);
        assert_eq!(booking.status, BookingStatus::Pending);
        assert!(matches!(booking.details, BookingDetails::Student(_)));
    }
}
