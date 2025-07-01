//! Admin User conversions.

use crate::{domain, error::SetPasswordError, presentation::dto};

impl TryFrom<dto::CreateUserAdmin> for domain::CreateUser {
    type Error = SetPasswordError;
    fn try_from(create_user: dto::CreateUserAdmin) -> Result<Self, Self::Error> {
        let create_user: domain::CreateUser = domain::CreateUser::new(
            create_user.id.into(),
            create_user.name,
            create_user.password,
            create_user.role.into(),
        )?;

        Ok(create_user)
    }
}
