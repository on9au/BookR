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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{PasswordHash, UserId, UserRole};
    use crate::error::{AppError, SetPasswordError};
    use chrono::Utc;

    fn dummy_user(is_admin: bool) -> User {
        User {
            id: UserId::from("ABC1234".to_string()),
            name: "John Smith".to_string(),
            password_hash: PasswordHash::hash("Str0ngPass!").unwrap(),
            session_hash: OnceLock::new(),
            role: if is_admin {
                UserRole::Admin
            } else {
                UserRole::Student
            },
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn is_admin_returns_true_for_admin() {
        let user = dummy_user(true);
        assert!(user.is_admin());
    }

    #[test]
    fn require_admin_fails_for_student() {
        let user = dummy_user(false);
        assert!(matches!(user.require_admin(), Err(AppError::Forbidden)));
    }

    #[test]
    fn set_password_valid_password_succeeds() {
        let mut user = dummy_user(false);
        assert!(user.set_password("B3tterPass!0910191").is_ok());
    }

    #[test]
    fn set_password_weak_password_fails() {
        let mut user = dummy_user(false);
        let result = user.set_password("1234");
        assert!(matches!(result, Err(SetPasswordError::Policy(..))));
    }

    #[test]
    fn session_hash_returns_consistent_digest() {
        let user = dummy_user(false);
        let hash1 = user.session_auth_hash();
        let hash2 = user.session_auth_hash();
        assert_eq!(hash1, hash2); // once-lock should cache it
    }

    #[test]
    fn create_user_with_valid_password_succeeds() {
        let user = CreateUser::new(
            UserId::from("ABC0001"),
            "Jane".into(),
            "Stro@ngPass1",
            UserRole::Student,
        );
        assert!(user.is_ok());
    }

    #[test]
    fn create_user_with_weak_password_fails() {
        let user = CreateUser::new(
            UserId::from("ABC0002"),
            "Jane".into(),
            "123",
            UserRole::Student,
        );
        assert!(matches!(user, Err(SetPasswordError::Policy(..))));
    }

    #[cfg(debug_assertions)]
    #[test]
    fn create_user_unvalidated_allows_weak_passwords() {
        let user = CreateUser::new_unvalidated(
            UserId::from("ABC0003"),
            "Jane".into(),
            "123",
            UserRole::Student,
        );
        assert!(user.is_ok());
    }
}
