//! # Backend for the BookR Website.
//!
//! This crate exposes APIs for the frontend to interact with the backend system, including
//! database access and room booking logic.
//!
//! ## Technology Stack
//! - Rust
//! - Tokio (async runtime)
//! - Axum (web framework)
//! - `SQLx` with `PostgreSQL` (async database driver)

#![warn(missing_docs)]
#![warn(missing_debug_implementations)]
#![warn(rust_2018_idioms)]
#![warn(clippy::all)]
#![warn(clippy::pedantic)]
#![warn(clippy::nursery)]
#![deny(unsafe_code)] // Prevent UB and memory safety issues
#![warn(unused_extern_crates)]
#![warn(unused_import_braces)]
#![warn(trivial_casts, trivial_numeric_casts)]

pub mod application;
pub mod config;
pub mod domain;
pub mod dto;
pub mod error;
pub mod infrastructure;
pub mod init;
pub mod middleware;
pub mod presentation;
pub mod state;
