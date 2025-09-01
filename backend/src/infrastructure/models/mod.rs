//! Database models for the backend.
//!
//! Contains the data structures and queries used to interact with the database.
//!
//! # Note
//! For other types which may rely on the models, please ensure you implement `From<model>` for those types.

mod booking;
mod condition;
mod enums;
mod pagination;
mod room;
mod settings;
mod temporary_lock;
mod time_slot;
mod user;

pub use booking::*;
pub use condition::*;
pub use enums::*;
pub use pagination::*;
pub use room::*;
pub use settings::*;
pub use temporary_lock::*;
pub use time_slot::*;
pub use user::*;
