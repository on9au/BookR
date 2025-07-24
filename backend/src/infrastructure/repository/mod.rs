//! Repository module for the backend.
//!
//! Houses database queries and interactions with the database.

mod booking;
mod condition;
mod room;
mod settings;
mod temporary_lock;
mod time_slot;
mod user;

pub use booking::*;
pub use condition::*;
pub use room::*;
pub use settings::*;
pub use temporary_lock::*;
pub use time_slot::*;
pub use user::*;

use crate::error::RepositoryError;

pub(super) type Result<T> = std::result::Result<T, RepositoryError>;

/// Struct for query options. Used to specify pagination and limits for database queries.
#[derive(Debug, Default)]
pub struct QueryOptions {
    /// Optional limit for the number of results to return.
    pub limit: Option<u64>,
    /// Optional offset for pagination.
    pub offset: Option<u64>,
}

impl QueryOptions {
    /// Creates a new instance of `QueryOptions`.
    ///
    /// # Returns
    /// A new instance of `QueryOptions`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            limit: None,
            offset: None,
        }
    }

    /// Sets the limit for the number of results to return.
    ///
    /// # Arguments
    /// - `limit` - The maximum number of results to return.
    ///
    /// # Returns
    /// A mutable reference to `self`.
    #[must_use]
    pub const fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the offset for pagination.
    ///
    /// # Arguments
    /// - `offset` - The number of results to skip before returning results.
    ///
    /// # Returns
    /// A mutable reference to `self`.
    #[must_use]
    pub const fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }
}
