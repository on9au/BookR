//! Condition models for the database.
//!
//! Contains the condition struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use derive_builder::Builder;
use sqlx::FromRow;

/// Represents a condition in the system.
#[derive(Debug, FromRow)]
pub struct Condition {
    /// Unique identifier for the condition as an integer
    pub condition_id: i64,
    /// The description of the condition
    pub description: String,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Create condition struct for creating a new condition.
///
/// This struct should be constructed via the [`CreateConditionBuilder`] only.
/// All fields are required
#[derive(Debug, Builder)]
#[builder(setter(into))]
pub struct CreateCondition {
    /// The description of the condition
    pub(in crate::infrastructure) description: String,
}

/// Update condition struct for updating an existing condition.
///
/// This struct should be constructed via the [`UpdateConditionBuilder`] only.
/// All fields are optional to support partial updates
#[derive(Debug, Default, Builder)]
#[builder(setter(into, strip_option), default)]
pub struct UpdateCondition {
    /// The description of the condition
    pub(in crate::infrastructure) description: Option<String>,
}
