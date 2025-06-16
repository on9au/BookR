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
