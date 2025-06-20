//! Routes for the backend application.
//!
//! This module defines the HTTP routes and their associated handlers.
//!
//! # Convention
//! Each module should have a public function `routes` that returns a `Router` instance.
//!
//! ## Example
//! ```
//! # async fn example_handler() -> &'static str { "Hello, World!" } // in a handler module.
//! use axum::Router;
//!
//! pub fn routes() -> Router {
//!     Router::new()
//!         .route("/example", axum::routing::get(example_handler))
//! }
//! ```
//!
//! # Registration
//! New routes should be registered in [`docs::create_swagger_ui`] for API documentation.
//! Handlers should be documented using [`utoipa`] for `OpenAPI` generation.
//! Please take a look at other modules for examples.

// Allow warnings for missing documentation
// Convention is followed instead.
#![allow(missing_docs)]
// Allow warnings for literal strings with formatting args
// Axum uses this pattern for paths.
#![allow(clippy::literal_string_with_formatting_args)]

pub mod admin;
pub mod auth;
pub mod availability;
pub mod booking;
pub mod condition;
pub mod docs;
pub mod health;
pub mod room;
pub mod root;
pub mod temporary_lock;
pub mod time_slot;
