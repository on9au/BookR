//! Condition conversions.

use crate::{domain, presentation::dto};

impl From<domain::Condition> for dto::ConditionStudent {
    fn from(condition: domain::Condition) -> Self {
        Self {
            id: condition.id.into(),
            description: condition.description,
            sort_order: condition.sort_order,
        }
    }
}
