//! Cron jobs for the backend

use crate::state::AppState;

pub mod availability_cache;

/// Spawns all cron jobs for the backend.
/// NOTE: This is where you would add more jobs in the future.
///
/// # Arguments
/// - `app_state` - The application state containing shared services and repositories.
pub async fn spawn_all(app_state: AppState) {
    availability_cache::spawn(app_state).await;
}
