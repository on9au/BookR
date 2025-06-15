//! Initialization logic for the backend.
//!
//! Sets up required services and starts the HTTP/HTTPS server.

use std::net::SocketAddr;

use anyhow::Context;
use tracing::{debug, info};

use crate::{config::GLOBAL_CONFIG, presentation::routes};

/// Initializes the backend and starts the server.
///
/// # Errors
/// Returns an error if:
/// - Any of the initialization steps fail.
/// - The Axum server fails to start, or returns an error during runtime.
pub async fn init() -> anyhow::Result<()> {
    let _db_pool = init_db().await?;

    // Start the server
    debug!("We are listening on HTTP only");

    let addr = GLOBAL_CONFIG
        .addr
        .parse::<SocketAddr>()
        .context("Failed to parse server address from configuration")?;

    let listener = tokio::net::TcpListener::bind(addr).await?;

    info!("listening on http://{}", addr);

    // Begin the server.
    axum::serve(listener, routes::root::routes()).await?;

    Ok(())
}

/// Initializes the database connection pool.
///
/// # Returns
/// A `PgPool` instance representing the database connection pool.
///
/// # Errors
/// Returns an error if the database connection fails.
async fn init_db() -> anyhow::Result<sqlx::PgPool> {
    // Create a connection pool to the PostgreSQL database
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(100)
        .min_connections(1)
        .connect(&GLOBAL_CONFIG.database_url)
        .await
        .context("Failed to connect to database.")?;

    Ok(pool)
}
