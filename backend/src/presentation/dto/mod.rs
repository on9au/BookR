//! DTO (Data Transfer Object) module for the backend.
//!
//! Objects sent and received by presentation layer.

mod admin;
mod auth;
mod availability;
mod booking;
mod condition;
mod health;
mod room;
mod temporary_lock;
mod time_slot;

pub use admin::*;
pub use auth::*;
pub use availability::*;
pub use booking::*;
pub use condition::*;
pub use health::*;
pub use room::*;
pub use temporary_lock::*;
pub use time_slot::*;

/// Pagination parameters for API endpoints.
#[derive(Debug, serde::Deserialize)]
pub struct PaginationParams {
    /// Page number for pagination, 1-based indexing.
    pub page: Option<u64>,
    /// Number of items per page, default to 10
    pub per_page: Option<u64>,
}
