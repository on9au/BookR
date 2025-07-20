//! Auth service module.

use std::{collections::HashSet, sync::Arc};

use axum_login::{AuthnBackend, AuthzBackend};

use crate::{
    domain,
    error::{AppError, RepoInternalExt, RepoOptionExt},
    infrastructure::repository::UserRepository,
};

/// Type alias for the authentication session. For convenience.
pub type AuthSession = axum_login::AuthSession<AuthService>;

/// `AuthSession` extension trait, simplifying access to the user.
/// Why not a function? Because I want to use it as a method on `AuthSession` directly.
/// also i love chaining methods.
pub trait AuthSessionExt {
    /// Returns the user from the session.
    /// Does not check roles.
    ///
    /// # Returns
    /// A reference to the user if it exists, or an `AppError` if not.
    ///
    /// # Errors
    /// Returns `AppError::Unauthorized` if the user is not authenticated.
    fn require_user(&self) -> Result<&domain::User, AppError>;
    /// Returns the user and validates admin role.
    ///
    /// # Returns
    /// A reference to the user if it exists and has admin role, or an `AppError` if not.
    ///
    /// # Errors
    /// `AppError::Unauthorized` if the user is not authenticated.
    /// `AppError::Forbidden` if the user does not have admin role.
    fn require_admin(&self) -> Result<&domain::User, AppError>;
}

impl AuthSessionExt for AuthSession {
    fn require_user(&self) -> Result<&domain::User, AppError> {
        self.user.as_ref().ok_or(AppError::Unauthorized)
    }

    fn require_admin(&self) -> Result<&domain::User, AppError> {
        let user = self.require_user()?;
        if user.role == domain::UserRole::Admin {
            Ok(user)
        } else {
            Err(AppError::Forbidden)
        }
    }
}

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
    ) -> Result<domain::User, AppError> {
        // Check if the user already exists
        if self
            .user_repo
            .get_by_id(&register_user.username)
            .await
            .map_repo_internal()?
            .is_some()
        {
            return Err(AppError::UserAlreadyExists);
        }

        // Create a new user
        let create_user = domain::CreateUser::new(
            register_user.username.into(),
            register_user.name,
            register_user.password,
            domain::UserRole::Student, // Default role for registration
        )?;

        // Save the user to the repository
        let id = self
            .user_repo
            .insert(create_user.into())
            .await
            .map_repo_internal()?;
        let user: domain::User = self
            .user_repo
            .get_by_id(&id)
            .await
            .map_repo_none(AppError::UserNotFound)?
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

    type Error = AppError;

    async fn authenticate(
        &self,
        creds: Self::Credentials,
    ) -> Result<Option<Self::User>, Self::Error> {
        let user: domain::User = self
            .user_repo
            .get_by_id(&creds.username)
            .await
            .map_repo_none(AppError::UserNotFound)?
            .into();

        if user.password_hash.verify(&creds.password)? {
            Ok(Some(user))
        } else {
            Err(AppError::InvalidCredentials)
        }
    }

    async fn get_user(
        &self,
        user_id: &axum_login::UserId<Self>,
    ) -> Result<Option<Self::User>, Self::Error> {
        let user_id: domain::UserId = user_id.as_str().into();

        let user = self
            .user_repo
            .get_by_id(&user_id.as_str())
            .await
            .map_repo_none(AppError::UserNotFound)?
            .into();

        Ok(Some(user))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AuthCredentials, AuthRegister, UserRole};
    use crate::infrastructure::repository::UserRepository;
    use sqlx::PgPool;

    #[sqlx::test]
    async fn register_user_successfully_creates_user(pool: PgPool) {
        let repo = UserRepository::new(pool.clone());
        let service = AuthService::new(repo);

        let register = AuthRegister {
            username: "testuser".into(),
            name: "Test User".into(),
            password: "StrongPassword123!".into(),
        };

        let user = service.register_user(register).await.unwrap();
        assert_eq!(user.id.as_str(), "testuser");
        assert_eq!(user.name, "Test User");
        assert_eq!(user.role, UserRole::Student);
    }

    #[sqlx::test]
    async fn register_user_fails_if_duplicate(pool: PgPool) {
        let repo = UserRepository::new(pool.clone());
        let service = AuthService::new(repo);

        let register = AuthRegister {
            username: "dupeuser".into(),
            name: "Test User".into(),
            password: "StrongPassword123!".into(),
        };

        service.register_user(register.clone()).await.unwrap();
        let result = service.register_user(register).await;
        assert!(matches!(result, Err(AppError::UserAlreadyExists)));
    }

    #[sqlx::test]
    async fn authenticate_user_with_correct_credentials(pool: PgPool) {
        let repo = UserRepository::new(pool.clone());
        let service = AuthService::new(repo);

        let register = AuthRegister {
            username: "loginuser".into(),
            name: "Login Test".into(),
            password: "SecurePass!123".into(),
        };

        service.register_user(register.clone()).await.unwrap();

        let creds = AuthCredentials {
            username: "loginuser".into(),
            password: "SecurePass!123".into(),
        };

        let user = service.authenticate(creds).await.unwrap().unwrap();
        assert_eq!(user.name, "Login Test");
    }

    #[sqlx::test]
    async fn authenticate_user_with_wrong_password_fails(pool: PgPool) {
        let repo = UserRepository::new(pool.clone());
        let service = AuthService::new(repo);

        let register = AuthRegister {
            username: "wrongpass".into(),
            name: "Wrong Pass".into(),
            password: "CorrectPassword1!".into(),
        };

        service.register_user(register.clone()).await.unwrap();

        let creds = AuthCredentials {
            username: "wrongpass".into(),
            password: "WrongPassword".into(),
        };

        let result = service.authenticate(creds).await;
        assert!(matches!(result, Err(AppError::InvalidCredentials)));
    }

    #[sqlx::test]
    async fn get_user_by_id_returns_correct_user(pool: PgPool) {
        let repo = UserRepository::new(pool.clone());
        let service = AuthService::new(repo);

        let register = AuthRegister {
            username: "getuser".into(),
            name: "Get User".into(),
            password: "Password123!120398120938103850fadfjaj;".into(),
        };

        service.register_user(register.clone()).await.unwrap();

        let user = service
            .get_user(&"getuser".to_string())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(user.id.as_str(), "getuser");
    }
}
