//! Condition DTOs.

/// Condition DTO for students.
#[derive(Debug, Clone, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConditionStudent {
    /// The ID of the condition.
    pub id: i64,
    /// Sort order
    pub sort_order: i64,
    /// The description of the condition.
    pub description: String,
}
