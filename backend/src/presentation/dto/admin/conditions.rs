//! Admin Condition DTOs.

use chrono::{DateTime, Utc};

/// Admin Condition DTO
#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConditionAdmin {
    /// The ID of the condition.
    pub id: i64,
    /// The description of the condition.
    pub description: String,
    /// Sort order
    pub sort_order: i64,
    /// Created at timestamp.
    pub created_at: DateTime<Utc>,
}

/// Admin Create Condition DTO
#[derive(Debug, serde::Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateConditionAdmin {
    /// The description of the condition.
    pub description: String,
}
