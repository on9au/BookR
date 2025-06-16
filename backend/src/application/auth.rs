//! Auth service module.

use std::{collections::HashSet, sync::Arc};

use axum_login::{AuthnBackend, AuthzBackend};

use crate::{domain, error::AuthServiceError, infrastructure::repository::UserRepository};

/// Type alias for the authentication session. For convenience.
pub type AuthSession = axum_login::AuthSession<AuthService>;

/// Auth service struct.
#[derive(Debug, Clone)]
pub struct AuthService {
    user_repo: Arc<UserRepository>,
    // password_policy_service: PasswordPolicy,
}

impl AuthService {
    /// Creates a new instance of `AuthService`.
    ///
    /// # Arguments
    /// - `user_repo` - An instance of `UserRepository` wrapped in an `Arc`.
    ///
    /// # Returns
    /// An instance of `AuthService`.
    pub fn new(user_repo: impl Into<Arc<UserRepository>>) -> Self {
        Self {
            user_repo: user_repo.into(),
            // password_policy_service: PasswordPolicy::default(),
        }
    }

    /// Registers a new user.
    ///
    /// (Note that this can be disabled in production)
    ///
    /// # Arguments
    /// - `register_user` - An instance of `domain::RegisterUser`.
    ///
    /// # Returns
    /// The regstered user
    ///
    /// # Errors
    /// Returns an `AuthServiceError` if the registration fails.
    pub async fn register_user(
        &self,
        register_user: domain::AuthRegister,
    ) -> Result<domain::User, AuthServiceError> {
        // Check if the user already exists
        if self
            .user_repo
            .get_by_id(&register_user.username)
            .await?
            .is_some()
        {
            return Err(AuthServiceError::UserAlreadyExists(
                register_user.username.into(),
            ));
        }

        // Create a new user
        let create_user = domain::CreateUser::new(
            register_user.username.into(),
            register_user.name,
            register_user.password,
            domain::UserRole::Student, // Default role for registration
        )?;

        // Save the user to the repository
        let id = self.user_repo.insert(create_user.into()).await?;
        let user: domain::User = self
            .user_repo
            .get_by_id(&id)
            .await?
            .ok_or_else(|| AuthServiceError::UserNotFound(id.into()))?
            .into();

        Ok(user)
    }
}

// Implementaiton of `axum-login`'s Authnbackend
// for authentication methods.
#[async_trait::async_trait]
impl AuthnBackend for AuthService {
    type User = domain::User;

    type Credentials = domain::AuthCredentials;

    type Error = AuthServiceError;

    async fn authenticate(
        &self,
        creds: Self::Credentials,
    ) -> Result<Option<Self::User>, Self::Error> {
        let user: domain::User = self
            .user_repo
            .get_by_id(&creds.username)
            .await?
            .ok_or_else(|| AuthServiceError::InvalidCredentials)?
            .into();

        if user.password_hash.verify(&creds.password)? {
            Ok(Some(user))
        } else {
            Err(AuthServiceError::InvalidCredentials)
        }
    }

    async fn get_user(
        &self,
        user_id: &axum_login::UserId<Self>,
    ) -> Result<Option<Self::User>, Self::Error> {
        let user_id: domain::UserId = user_id.as_str().into();

        let user = self.user_repo.get_by_id(&user_id.as_str()).await?;

        user.map_or_else(
            || Err(AuthServiceError::UserNotFound(user_id)),
            |user| Ok(Some(user.into())),
        )
    }
}

// Implementaiton of `axum-login`'s Authzbackend
// for permission methods.
#[async_trait::async_trait]
impl AuthzBackend for AuthService {
    type Permission = domain::UserRole;

    async fn get_user_permissions(
        &self,
        user: &Self::User,
    ) -> Result<HashSet<Self::Permission>, Self::Error> {
        let hashset = HashSet::from_iter([user.role]);
        Ok(hashset)
    }
}
