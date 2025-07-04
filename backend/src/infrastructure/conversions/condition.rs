//! Condition conversions.

use crate::{domain, infrastructure::models};

impl From<models::Condition> for domain::Condition {
    fn from(model: models::Condition) -> Self {
        Self {
            id: model.id.into(),
            description: model.description,
            created_at: model.created_at,
        }
    }
}

impl From<domain::Condition> for models::Condition {
    fn from(condition: domain::Condition) -> Self {
        Self {
            id: condition.id.into(),
            description: condition.description,
            created_at: condition.created_at,
            deleted_at: None,
        }
    }
}

impl From<domain::CreateCondition> for models::CreateCondition {
    fn from(create: domain::CreateCondition) -> Self {
        Self {
            id: create.id.map(Into::into),
            description: create.description,
        }
    }
}
