//! Admin Condition conversions.

use crate::{domain, presentation::dto};

impl From<domain::Condition> for dto::ConditionAdmin {
    fn from(condition: domain::Condition) -> Self {
        Self {
            id: condition.id.into(),
            description: condition.description,
            sort_order: condition.sort_order,
            created_at: condition.created_at,
        }
    }
}

impl From<dto::CreateConditionAdmin> for domain::CreateCondition {
    fn from(create_condition: dto::CreateConditionAdmin) -> Self {
        Self {
            id: None,
            description: create_condition.description,
        }
    }
}
