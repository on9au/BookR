//! Infra services
//!
//! Contains services that are on the infrastructure layer.

use crate::error::RepositoryError;

pub mod availability_cache;
pub mod availability_query;

pub(super) type Result<T> = std::result::Result<T, RepositoryError>;
