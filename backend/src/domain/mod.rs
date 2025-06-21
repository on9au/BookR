//! Domain layer
//!
//! Contains core domain logic of the application.
//! Defines behaviour rich entities, value types, and business rules that represent the
//! core functionality of the system.
//!
//! Follows the Domain-Driven Design (DDD) principles.

mod command_objects;
mod entities;
mod id_types;
mod services;
mod value_objects;

pub use command_objects::*;
pub use entities::*;
pub use id_types::*;
pub use services::*;
pub use value_objects::*;
