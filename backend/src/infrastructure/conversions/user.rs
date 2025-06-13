//! User conversions.

use std::sync::OnceLock;

use crate::{domain, infrastructure::models};

impl From<models::User> for domain::User {
    fn from(model: models::User) -> Self {
        Self {
            id: model.id.into(),
            name: model.name,
            password_hash: model.password_hash.into(),
            session_hash: OnceLock::new(),
            role: model.role.into(),
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

impl From<domain::User> for models::User {
    fn from(user: domain::User) -> Self {
        Self {
            id: user.id.into(),
            name: user.name,
            password_hash: user.password_hash.into(),
            role: user.role.into(),
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

impl From<domain::CreateUser> for models::CreateUser {
    fn from(create: domain::CreateUser) -> Self {
        Self {
            id: create.id.into(),
            name: create.name,
            password_hash: create.password_hash.into(),
            role: create.role.into(),
        }
    }
}
