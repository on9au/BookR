//! Condition entity definition.

use chrono::{DateTime, Utc};

use crate::domain::ConditionId;

/// Represents a condition in the system.
#[derive(Debug)]
pub struct Condition {
    /// Unique identifier for the condition as an integer
    pub id: ConditionId,
    /// The description of the condition
    pub description: String,
    /// Sort order
    pub sort_order: i64,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Create condition struct for creating a new condition.
#[derive(Debug)]
pub struct CreateCondition {
    /// Unique identifier for the condition as an integer
    pub id: Option<ConditionId>,
    /// The description of the condition
    pub description: String,
}
