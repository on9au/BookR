//! User entity definition.

use chrono::{DateTime, Utc};

use crate::domain::{UserId, UserRole};

/// Represents a user in the system.
#[derive(Debug)]
pub struct User {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub id: UserId,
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

/// Create user struct for creating a new user.
#[derive(Debug)]
pub struct CreateUser {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub id: UserId,
    /// A student's full name
    pub name: String,
    /// The password stored as an Argon2 hash
    pub password_hash: String,
    /// A student's role in the system
    pub role: UserRole,
}

impl User {
    /// Is the user an admin?
    ///
    /// # Returns
    /// `true` if the user is an admin, `false` otherwise.
    #[must_use]
    pub fn is_admin(&self) -> bool {
        self.role == UserRole::Admin
    }
}
