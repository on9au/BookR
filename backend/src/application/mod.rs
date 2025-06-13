//! Application layer containing services, which form core business logic.
//!
//! Follows DDD-like principles, where services encapsulate business logic and interact with the domain layer.
//!
//! Services interact with the database and form the core business logic of the application.
//! Handlers interact with these services to perform operations.

mod auth;
mod availability;
mod booking;
mod temporary_lock;

pub use auth::*;
pub use availability::*;
pub use booking::*;
pub use temporary_lock::*;
