//! Database models for the backend.
//!
//! Contains the data structures and queries used to interact with the database.
//!
//! # Note
//! For other types which may rely on the models, please ensure you implement `From<model>` for those types.

use chrono::{DateTime, NaiveTime, Utc};
use sqlx::FromRow;

/// Represents user roles in the system.
#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "user_role")] // matches Postgres enum
pub enum UserRole {
    /// Represents a student user
    /// with limited access to the system.
    #[sqlx(rename = "student")]
    Student,
    /// Represents an admin user
    /// with full access to the system.
    #[sqlx(rename = "admin")]
    Admin,
}

/// Represents the status of a specific booking.
#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "booking_status")] // matches Postgres enum
pub enum BookingStatus {
    /// Booking is pending approval
    #[sqlx(rename = "pending")]
    Pending,
    /// Booking is approved
    #[sqlx(rename = "approved")]
    Approved,
    /// Booking is denied
    #[sqlx(rename = "denied")]
    Denied,
    /// Booking is cancelled
    #[sqlx(rename = "cancelled")]
    Cancelled,
    /// Booking is considered a blockout created by an admin
    #[sqlx(rename = "admin_blocked")]
    AdminBlocked,
}

/// Represents a user in the system.
#[derive(Debug, FromRow)]
pub struct User {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub user_id: String,
    /// A student's full name
    pub name: String,
    /// The password stored as an Argon2 hash
    pub password_hash: String,
    /// A student's role in the system
    pub role: UserRole,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Represents a room in the system.
#[derive(Debug, FromRow)]
pub struct Room {
    /// Unique identifier for the room as an integer
    pub room_id: u64,
    /// The name of the room
    pub name: String,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Represents a condition in the system.
#[derive(Debug, FromRow)]
pub struct Condition {
    /// Unique identifier for the condition as an integer
    pub condition_id: u64,
    /// The name of the condition
    pub name: String,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Represents a booking in the system.
#[derive(Debug, FromRow)]
pub struct Booking {
    /// Unique identifier for the booking as an integer
    pub booking_id: u64,
    /// The ID of the user who made the booking
    pub user_id: String,
    /// The ID of the room being booked
    pub room_id: u64,
    /// The ID of the time slot being booked
    pub time_slot_id: u64,
    /// The status of the booking
    pub status: BookingStatus,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Represents a time slot in the system.
#[derive(Debug, FromRow)]
pub struct TimeSlot {
    /// Unique identifier for the time slot as an integer
    pub time_slot_id: u64,
    /// The name of the time slot
    pub name: String,
    /// The start time of the time slot
    pub start_time: NaiveTime,
    /// The end time of the time slot
    pub end_time: NaiveTime,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}
