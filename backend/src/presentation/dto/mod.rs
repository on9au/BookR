//! DTO (Data Transfer Object) module for the backend.
//!
//! Objects sent and received by presentation layer.

mod auth;
mod health;

pub use auth::*;
pub use health::*;
