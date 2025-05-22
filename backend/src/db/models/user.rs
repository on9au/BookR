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
    pub user_id: String,
    /// A student's full name
    pub name: String,
    /// The password stored as an Argon2 hash
    pub password_hash: String,
    /// A student's role in the system
    pub role: enums::UserRole,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
    /// Updated at timestamp
    pub updated_at: DateTime<Utc>,
}

/// Create user struct for creating a new user.
#[derive(Debug)]
pub struct CreateUser {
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
    pub role: enums::UserRole,
}

/// Update user struct for updating an existing user.
#[derive(Debug)]
pub struct UpdateUser {
    /// A student's full name
    pub name: Option<String>,
    /// The password stored as an Argon2 hash
    pub password_hash: Option<String>,
    /// A student's role in the system
    pub role: Option<enums::UserRole>,
}
