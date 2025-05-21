//! Initialization logic for the backend.
//!
//! Sets up required services and starts the HTTP/HTTPS server.

use anyhow::Context;

use crate::config::GLOBAL_CONFIG;

/// Initializes the backend and starts the server.
///
/// Called by [`main()`] during application startup.
///
/// # Panics
/// Panics if environment variables or configuration are invalid.
pub async fn init() -> anyhow::Result<()> {
    let db_pool = init_db().await?;

    Ok(())
}

/// Initializes the database connection pool.
///
/// # Returns
/// A `SqlitePool` instance representing the database connection pool.
///
/// # Errors
/// Returns an error if the database connection fails.
async fn init_db() -> anyhow::Result<sqlx::SqlitePool> {
    // Create a connection pool to the SQLite database
    let pool = sqlx::SqlitePool::connect(&GLOBAL_CONFIG.database_url)
        .await
        .context("Failed to connect to database.")?;

    Ok(pool)
}
