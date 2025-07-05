//! User entity definition.

use std::sync::OnceLock;

use axum_login::AuthUser;
use chrono::{DateTime, Utc};
use sha2::Digest;

use crate::{
    domain::{PasswordHash, PasswordPolicy, UserId, UserRole},
    error::{AppError, SetPasswordError},
};

/// Represents a user in the system.
#[derive(Debug, Clone)]
pub struct User {
    /// Unique identifier for the user.
    /// String format to follow the school's user ID format.
    ///
    /// e.g. `ABC0001`
    pub id: UserId,
    /// A student's full name
    pub name: String,
    /// The password stored as an Argon2 hash
    pub password_hash: PasswordHash,
    /// Session hash for the user, used for session management.
    pub session_hash: OnceLock<[u8; 32]>,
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
    pub password_hash: PasswordHash,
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

    /// Ensure the user is an admin, or return `AppError::Forbidden`.
    #[allow(clippy::missing_errors_doc)] // error is supposed to be propagated anyways
    pub fn require_admin(&self) -> Result<(), AppError> {
        if self.is_admin() {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    /// Set the password of a user.
    ///
    /// # Arguments
    /// - `plain` - The plain text password to set.
    ///
    /// # Errors
    /// Returns an error if the password does not meet the policy requirements or if hashing fails.
    pub fn set_password(&mut self, plain: impl AsRef<str>) -> Result<(), SetPasswordError> {
        PasswordPolicy::validate(plain.as_ref(), [self.id.as_str(), self.name.as_str()])?;
        self.password_hash = PasswordHash::hash(plain)?;
        Ok(())
    }
}

impl AuthUser for User {
    type Id = String;

    fn id(&self) -> Self::Id {
        self.id.as_str().to_string()
    }

    fn session_auth_hash(&self) -> &[u8] {
        self.session_hash
            .get_or_init(|| sha2::Sha256::digest(self.password_hash.as_str().as_bytes()).into())
            .as_ref()
    }
}

impl CreateUser {
    /// Create a new user with the provided details.
    ///
    /// # Arguments
    /// - `id` - Unique identifier for the user.
    /// - `name` - A student's full name.
    /// - `password` - The password in plain text to be validated and hashed.
    /// - `role` - A student's role in the system.
    ///
    /// # Errors
    /// Returns an error if the password does not meet the policy requirements or if hashing fails.
    pub fn new(
        id: UserId,
        name: String,
        password: impl AsRef<str>,
        role: UserRole,
    ) -> Result<Self, SetPasswordError> {
        // validate and hash the password
        PasswordPolicy::validate(password.as_ref(), [id.as_str(), name.as_str()])?;
        let password_hash = PasswordHash::hash(password)?;

        // return the new user
        Ok(Self {
            id,
            name,
            password_hash,
            role,
        })
    }

    /// Dev only functino to create a new user without a password meeting the policy.
    ///
    /// # Arguments
    /// - `id` - Unique identifier for the user.
    /// - `name` - A student's full name.
    /// - `password` - The password in plain text to be hashed (NOT VALIDATED).
    /// - `role` - A student's role in the system.
    ///
    /// # Errors
    /// Returns an error if hashing fails.
    #[cfg(debug_assertions)] // dev only
    pub fn new_unvalidated(
        id: UserId,
        name: String,
        password: impl AsRef<str>,
        role: UserRole,
    ) -> Result<Self, SetPasswordError> {
        // hash the password without validation
        let password_hash = PasswordHash::hash(password)?;

        // return the new user
        Ok(Self {
            id,
            name,
            password_hash,
            role,
        })
    }
}
