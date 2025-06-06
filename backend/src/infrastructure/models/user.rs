//! User model for the database.
//!
//! Contains the user struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use derive_builder::Builder;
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
///
/// This struct should be constructed via the [`CreateUserBuilder`] only.
/// All fields are required
#[derive(Debug, Builder)]
#[builder(setter(into))]
pub struct CreateUser {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub(in crate::infrastructure) user_id: String,
    /// A student's full name
    pub(in crate::infrastructure) name: String,
    /// The password stored as an Argon2 hash
    pub(in crate::infrastructure) password_hash: String,
    /// A student's role in the system
    pub(in crate::infrastructure) role: enums::UserRole,
}

/// Update user struct for updating an existing user.
///
/// This struct should be constructed via the [`UpdateUserBuilder`] only.
/// All fields are optional to support partial updates
#[derive(Debug, Default, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct UpdateUser {
    /// A student's full name
    pub(in crate::infrastructure) name: Option<String>,
    /// The password stored as an Argon2 hash
    pub(in crate::infrastructure) password_hash: Option<String>,
    /// A student's role in the system
    pub(in crate::infrastructure) role: Option<enums::UserRole>,
}
