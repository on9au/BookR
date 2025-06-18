//! DTO (Data Transfer Object) module for the backend.
//!
//! Objects sent and received by presentation layer.

mod auth;
mod availability;
mod booking;
mod health;
mod room;
mod time_slot;

pub use auth::*;
pub use availability::*;
pub use booking::*;
pub use health::*;
pub use room::*;
pub use time_slot::*;
