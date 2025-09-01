//! DTO (Data Transfer Object) module for the backend.
//!
//! Objects sent and received by presentation layer.

mod admin;
mod auth;
mod availability;
mod booking;
mod condition;
mod health;
mod pagination;
mod room;
mod temporary_lock;
mod time_slot;

pub use admin::*;
pub use auth::*;
pub use availability::*;
pub use booking::*;
pub use condition::*;
pub use health::*;
pub use pagination::*;
pub use room::*;
pub use temporary_lock::*;
pub use time_slot::*;
