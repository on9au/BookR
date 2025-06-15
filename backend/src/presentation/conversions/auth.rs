//! Auth conversions.

use crate::{domain, presentation::dto};

impl From<dto::AuthCredentials> for domain::AuthCredentials {
    fn from(credentials: dto::AuthCredentials) -> Self {
        domain::AuthCredentials {
            username: credentials.username,
            password: credentials.password,
        }
    }
}
