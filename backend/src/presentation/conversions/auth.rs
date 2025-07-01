//! Auth conversions.

use crate::{domain, presentation::dto};

impl From<dto::AuthCredentials> for domain::AuthCredentials {
    fn from(credentials: dto::AuthCredentials) -> Self {
        Self {
            username: credentials.username,
            password: credentials.password,
        }
    }
}

impl From<dto::AuthRegister> for domain::AuthRegister {
    fn from(register: dto::AuthRegister) -> Self {
        Self {
            username: register.username,
            name: register.name,
            password: register.password,
        }
    }
}

impl From<domain::User> for dto::User {
    fn from(user: domain::User) -> Self {
        Self {
            id: user.id.to_string(),
            name: user.name,
            role: user.role.into(),
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

impl From<domain::UserRole> for dto::UserRole {
    fn from(role: domain::UserRole) -> Self {
        match role {
            domain::UserRole::Student => Self::Student,
            domain::UserRole::Admin => Self::Admin,
        }
    }
}

impl From<dto::UserRole> for domain::UserRole {
    fn from(role: dto::UserRole) -> Self {
        match role {
            dto::UserRole::Student => Self::Student,
            dto::UserRole::Admin => Self::Admin,
        }
    }
}
