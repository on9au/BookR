//! Database enums for the backend.
//!
//! Contains the enumerations used throughout the database models.

/// Represents user roles in the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "user_role", rename_all = "snake_case")] // matches Postgres enum
pub enum UserRole {
    /// Represents a student user
    /// with limited access to the system.
    Student,
    /// Represents an admin user
    /// with full access to the system.
    Admin,
}

/// Represents the status of a specific booking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "booking_status", rename_all = "snake_case")] // matches Postgres enum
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
