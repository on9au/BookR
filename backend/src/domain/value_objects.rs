//! Value objects for the domain layer.
//!
//! Contains immutable types that represent domain concepts without identity.
//! These types encapsulate business rules and logic,
//! ensuring that the domain model remains consistent and valid.

use std::fmt::Display;

use argon2::{
    Argon2, PasswordHash as Argon2PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use chrono::{DateTime, NaiveDate, Utc};

use crate::error::PasswordHashError;

/// Represents user roles in the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// Details for student bookings
    Student(BookingDetailsStudent),
    /// Details for admin blockout bookings
    AdminBlockout(BookingDetailsAdminBlockout),
}

/// Student bookings. Only applies for all status except `AdminBlockout`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookingDetailsStudent {
    /// Purpose of the booking
    pub purpose: String,
    /// Attendees of the booking
    pub attendees: String,
    /// Requirements for the booking
    pub requirements: String,
}

impl From<BookingDetailsStudent> for BookingDetails {
    fn from(value: BookingDetailsStudent) -> Self {
        Self::Student(value)
    }
}

/// Admin blockout bookings. Only applies for `AdminBlockout` status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookingDetailsAdminBlockout {
    /// The reason for the admin blockout
    pub reason: String,
}

impl From<BookingDetailsAdminBlockout> for BookingDetails {
    fn from(value: BookingDetailsAdminBlockout) -> Self {
        Self::AdminBlockout(value)
    }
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

    /// Hashes a plaintext password into a `PasswordHash` using `argon2`.
    ///
    /// Recommended to run this in spawn blocking context.
    ///
    /// # Arguments
    /// - `plain` - The plaintext password to hash.
    ///
    /// # Returns
    /// A `PasswordHash` containing the hashed password.
    ///
    /// # Errors
    /// An error is returned if `argon2` fails to hash the password.
    pub fn hash(plain: impl AsRef<str>) -> Result<Self, PasswordHashError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let hash = argon2
            .hash_password(plain.as_ref().as_bytes(), &salt)
            .map_err(|e| PasswordHashError::Hashing(e.to_string()))?
            .to_string();

        Ok(Self(hash))
    }

    /// Verifies a plaintext password against the stored `PasswordHash`.
    ///
    /// Recommended to run this in spawn blocking context.
    ///
    /// # Arguments
    /// - `plain` - The plaintext password to verify.
    ///
    /// # Returns
    /// `true` if the password matches the hash, `false` otherwise.
    ///
    /// # Errors
    /// An error is returned if the hash cannot be parsed or if verification fails.
    pub fn verify(&self, plain: impl AsRef<str>) -> Result<bool, PasswordHashError> {
        let parsed_hash = Argon2PasswordHash::new(&self.0)
            .map_err(|e| PasswordHashError::Hashing(e.to_string()))?;
        let argon2 = Argon2::default();
        Ok(argon2
            .verify_password(plain.as_ref().as_bytes(), &parsed_hash)
            .is_ok())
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

impl Display for BookingDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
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

/// Auth credentials type.
#[derive(Debug, Clone)]
pub struct AuthCredentials {
    /// Username for authentication.
    pub username: String,
    /// Password for authentication.
    pub password: String,
}

/// Auth Register type.
#[derive(Debug, Clone)]
pub struct AuthRegister {
    /// Username for registration.
    pub username: String,
    /// Name for registration.
    pub name: String,
    /// Password for registration.
    pub password: String,
}

/// Availability status for a time slot or room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)] // variants are self-explanatory
pub enum AvailabilityStatus {
    Available,
    Unavailable,
}
