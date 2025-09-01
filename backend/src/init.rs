//! Initialization logic for the backend.
//!
//! Sets up required services and starts the HTTP/HTTPS server.

use std::net::SocketAddr;

use anyhow::Context;
use axum_login::{
    AuthManagerLayer, AuthManagerLayerBuilder,
    tower_sessions::{Expiry, MemoryStore, SessionManagerLayer, cookie::SameSite},
};
use tracing::info;

use crate::{
    application::AuthService, config::GLOBAL_CONFIG, jobs, presentation::routes, state::AppState,
};

/// Initializes the backend and starts the server.
///
/// # Errors
/// Returns an error if:
/// - Any of the initialization steps fail.
/// - The Axum server fails to start, or returns an error during runtime.
pub async fn init() -> anyhow::Result<()> {
    // Initialize the DB
    let db_pool = init_db().await.context("Failed to setup DB")?;

    // Initialize the application state
    let app_state = AppState::new(db_pool);

    // Create the authentication service (managed via `axum-login`)
    let auth_layer = setup_auth_layer(&app_state);

    // Begin cron jobs
    jobs::spawn_all(app_state.clone()).await;

    // Start the server
    let addr = GLOBAL_CONFIG
        .addr
        .parse::<SocketAddr>()
        .context("Failed to parse server address from configuration")?;

    let listener = tokio::net::TcpListener::bind(addr).await?;

    info!("listening on http://{}", addr);

    // Begin the server.
    axum::serve(listener, routes::root::routes(auth_layer, app_state)).await?;

    Ok(())
}

/// Development-only function to initialize the server state.
///
/// # Returns
/// An `AppState` instance containing the initialized application state.
///
/// # Errors
/// Returns an error if the database connection fails.
#[cfg(debug_assertions)] // dev only
pub async fn dev_init() -> anyhow::Result<(AppState, sqlx::PgPool)> {
    // Initialize the DB
    let db_pool = init_db().await.context("Failed to setup DB")?;
    // Initialize the application state
    let app_state = AppState::new(db_pool.clone());
    Ok((app_state, db_pool))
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

/// Sets up the authentication layer using `axum-login` and a session store.
///
/// # Arguments
/// - `app_state`: A reference to the application state containing the authentication service.
///
/// # Returns
/// An `AuthManagerLayer` instance configured with the provided database pool and session store.
fn setup_auth_layer(app_state: &AppState) -> AuthManagerLayer<AuthService, MemoryStore> {
    #[cfg(not(debug_assertions))]
    let same_site = SameSite::Strict;
    #[cfg(not(debug_assertions))]
    let secure = true;

    #[cfg(debug_assertions)]
    let same_site = SameSite::Lax;
    #[cfg(debug_assertions)]
    let secure = false;

    #[cfg(debug_assertions)]
    tracing::warn!(
        "Running in debug mode: session cookies are not secure and have lax same-site policy"
    );

    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store)
        .with_http_only(true)
        .with_expiry(Expiry::OnInactivity(
            axum_login::tower_sessions::cookie::time::Duration::days(7),
        ))
        .with_same_site(same_site)
        .with_secure(secure);

    let auth_service = app_state.auth_service.clone();
    let auth_layer: AuthManagerLayer<AuthService, MemoryStore> =
        AuthManagerLayerBuilder::new(auth_service, session_layer).build();

    auth_layer
}
