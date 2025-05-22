//! Condition models for the database.
//!
//! Contains the condition struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use sqlx::FromRow;

/// Represents a condition in the system.
#[derive(Debug, FromRow)]
pub struct Condition {
    /// Unique identifier for the condition as an integer
    pub condition_id: i64,
    /// The name of the condition
    pub name: String,
    /// Created at timestamp
    pub created_at: DateTime<Utc>,
}

/// Create condition struct for creating a new condition.
#[derive(Debug)]
pub struct CreateCondition {
    /// The name of the condition
    pub name: String,
}

/// Update condition struct for updating an existing condition.
#[derive(Debug)]
pub struct UpdateCondition {
    /// The name of the condition
    pub name: Option<String>,
}
