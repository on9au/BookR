//! Query services
//!
//! Read-only services for querying data from the database.
//!
//! Serces the application layer with data retrieval capabilities.

use crate::error::RepositoryError;

pub mod availability;

pub(super) type Result<T> = std::result::Result<T, RepositoryError>;
