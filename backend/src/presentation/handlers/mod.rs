//! Handlers for the API endpoints.
//!
//! This module defines the HTTP handlers for the backend API.
//!
//! Note: Handlers will be documented via [`utoipa`] for `OpenAPI` generation.

// Disable warnings for missing documentation
// Handlers will use `utoipa` for OpenAPI generation
#![allow(missing_docs)]
#![allow(clippy::missing_errors_doc)]

pub mod admin;
pub mod auth;
pub mod availability;
pub mod booking;
pub mod condition;
pub mod health;
pub mod room;
pub mod temporary_lock;
pub mod time_slot;
