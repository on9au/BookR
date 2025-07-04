//! Condition models for the database.
//!
//! Contains the condition struct, and related structs to interact with the database.

use chrono::{DateTime, Utc};
use sqlx::FromRow;

/// Represents a condition in the system.
#[derive(Debug, FromRow)]
pub struct Condition {
    /// Unique identifier for the condition as an integer
    pub(in crate::infrastructure) id: i64,
    /// The description of the condition
    pub(in crate::infrastructure) description: String,
    /// Sort order
    pub(in crate::infrastructure) sort_order: i64,
    /// Created at timestamp
    pub(in crate::infrastructure) created_at: DateTime<Utc>,
    #[allow(dead_code)]
    /// Deleted at timestamp, if the condition is deleted
    pub(in crate::infrastructure) deleted_at: Option<DateTime<Utc>>,
}

/// Create condition struct for creating a new condition.
#[derive(Debug)]
pub struct CreateCondition {
    /// Unique identifier for the condition as an integer
    pub(in crate::infrastructure) id: Option<i64>,
    /// The description of the condition
    pub(in crate::infrastructure) description: String,
}
