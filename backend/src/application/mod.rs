//! Application layer containing services, which form core business logic.
//!
//! Follows DDD-like principles, where services encapsulate business logic and interact with the domain layer.
//!
//! Services interact with the database and form the core business logic of the application.
//! Handlers interact with these services to perform operations.

mod auth;
mod availability;
mod booking;
mod condition;
mod room;
mod settings;
mod temporary_lock;
mod time_slot;
mod user;

#[cfg(test)]
mod booking_test;

pub use auth::*;
pub use availability::*;
pub use booking::*;
pub use condition::*;
pub use room::*;
pub use settings::*;
pub use temporary_lock::*;
pub use time_slot::*;
pub use user::*;
