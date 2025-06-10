//! Value objects for the domain layer.
//!
//! Contains immutable types that represent domain concepts without identity.
//! These types encapsulate business rules and logic,
//! ensuring that the domain model remains consistent and valid.

use chrono::{DateTime, NaiveDate, Utc};

/// Represents user roles in the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserRole {
    /// Represents a student user
    /// with limited access to the system.
    Student,
    /// Represents an admin user
    /// with full access to the system.
    Admin,
}

/// Represents the status of a specific booking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookingStatus {
    /// Booking is pending approval
    Pending,
    /// Booking is approved
    Approved,
    /// Booking is rejected
    Rejected,
    /// Booking is cancelled
    Cancelled,
    /// Booking is considered a blockout created by an admin
    AdminBlockout,
}

/// Represents the details of a booking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookingDetails {
    /// Student bookings. Only applies for all status except `AdminBlockout`.
    Student {
        /// Purpose of the booking
        purpose: String,
        /// Attendees of the booking
        attendees: String,
        /// Requirements for the booking
        requirements: String,
    },
    /// Admin blockout bookings. Only applies for `AdminBlockout` status.
    AdminBlockout {
        /// The reason for the admin blockout
        reason: String,
    },
}

/// Password Hash type.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PasswordHash(String);

impl PasswordHash {
    /// Returns the inner string representation of the password hash.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Creates a new `PasswordHash` from a string.
    #[must_use]
    pub const fn new(hash: String) -> Self {
        Self(hash)
    }
}

impl From<String> for PasswordHash {
    fn from(hash: String) -> Self {
        Self(hash)
    }
}

impl From<&str> for PasswordHash {
    fn from(hash: &str) -> Self {
        Self(hash.to_owned())
    }
}

impl From<PasswordHash> for String {
    fn from(hash: PasswordHash) -> Self {
        hash.0
    }
}

/// Booking Date type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BookingDate(NaiveDate);

impl BookingDate {
    /// Returns the inner `NaiveDate` representation of the booking date.
    #[must_use]
    pub const fn value(self) -> NaiveDate {
        self.0
    }

    /// Is the booking date in the past?
    #[must_use]
    pub fn is_past(self) -> bool {
        self.0 < Utc::now().date_naive()
    }

    /// Is the booking date today?
    #[must_use]
    pub fn is_today(self) -> bool {
        self.0 == Utc::now().date_naive()
    }

    /// Creates a new `BookingDate` from a `NaiveDate`.
    #[must_use]
    pub const fn new(date: NaiveDate) -> Self {
        Self(date)
    }
}

impl From<NaiveDate> for BookingDate {
    fn from(d: NaiveDate) -> Self {
        Self(d)
    }
}

impl From<BookingDate> for NaiveDate {
    fn from(d: BookingDate) -> Self {
        d.0
    }
}

/// Expires At type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExpiresAt(DateTime<Utc>);

impl ExpiresAt {
    /// Returns the inner `DateTime<Utc>` representation of the expiration time.
    #[must_use]
    pub const fn value(self) -> DateTime<Utc> {
        self.0
    }

    /// Did the expiration time pass?
    #[must_use]
    pub fn is_expired(self) -> bool {
        Utc::now() > self.0
    }

    /// Creates a new `ExpiresAt` from a `DateTime<Utc>`.
    #[must_use]
    pub const fn new(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }
}

impl From<DateTime<Utc>> for ExpiresAt {
    fn from(dt: DateTime<Utc>) -> Self {
        Self(dt)
    }
}

impl From<ExpiresAt> for DateTime<Utc> {
    fn from(e: ExpiresAt) -> Self {
        e.0
    }
}
