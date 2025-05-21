//! # BookR Website - `Backend`
//!
//! This crate is the backend for the BookR Website.
//!
//! It provides the API for the frontend to interact with the database and perform various operations.
//!
//! ## Technology Stack
//!
//! - Rust
//! - Tokio
//! - Axum
//! - Sqlx (Sqlite)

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

pub mod init;
