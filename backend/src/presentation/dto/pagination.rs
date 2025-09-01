//! Pagination DTOs.

#![allow(clippy::option_if_let_else)]

use serde::{Deserialize, Serialize};

/// Offset Paginated ressponse for a list of itmes.
#[derive(Debug, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OffsetPageDto<T> {
    /// Items in the current page.
    pub items: Vec<T>,
    /// Total number of items available.
    pub total: u64,
    /// Offset
    pub offset: u64,
    /// Limit of items per page.
    pub limit: u64,
}

#[derive(Debug, Clone, Copy, Deserialize, utoipa::ToSchema)]
#[allow(missing_docs)]
#[serde(rename_all = "camelCase")]
pub enum SortDir {
    Asc,
    Desc,
}
