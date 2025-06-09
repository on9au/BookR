//! User model for the database.
//!
//! Contains the user struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use sqlx::FromRow;

use super::enums;

/// Represents a user in the system.
#[derive(Debug, FromRow)]
pub struct User {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub(in crate::infrastructure) id: String,
    /// A student's full name
    pub(in crate::infrastructure) name: String,
    /// The password stored as an Argon2 hash
    pub(in crate::infrastructure) password_hash: String,
    /// A student's role in the system
    pub(in crate::infrastructure) role: enums::UserRole,
    /// Created at timestamp
    pub(in crate::infrastructure) created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub(in crate::infrastructure) updated_at: DateTime<Utc>,
}

/// Create user struct for creating a new user.
#[derive(Debug)]
pub struct CreateUser {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub(in crate::infrastructure) id: String,
    /// A student's full name
    pub(in crate::infrastructure) name: String,
    /// The password stored as an Argon2 hash
    pub(in crate::infrastructure) password_hash: String,
    /// A student's role in the system
    pub(in crate::infrastructure) role: enums::UserRole,
}
