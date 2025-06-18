//! DTO (Data Transfer Object) module for the backend.
//!
//! Objects sent and received by presentation layer.

mod auth;
mod booking;
mod health;
mod room;
mod time_slot;

pub use auth::*;
pub use booking::*;
pub use health::*;
pub use room::*;
pub use time_slot::*;
