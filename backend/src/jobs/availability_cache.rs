//! Availability Cache Revalidation Job

use crate::state::AppState;

/// Starts a loop that revalidates availability cache every 2 minutes.
#[allow(clippy::unused_async)] // tokio::spawn must be in async context
pub async fn spawn(app_state: AppState) {
    tokio::spawn(async move {
        tracing::info!("Starting availability cache revalidation job...");

        loop {
            // Begin revalidation
            if let Err(e) = app_state
                .availability_cache_service
                .update_range_with_settings(&app_state.settings_service)
                .await
            {
                tracing::warn!("Cache refresh failed: {e:?}");
            }

            tracing::info!("Availability cache refresh cycle complete.");
            tokio::time::sleep(std::time::Duration::from_secs(120)).await;
        }
    });
}
