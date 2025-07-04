//! Availability Cache Revalidation Job

use chrono::{Duration, Utc};
use tracing::{info, warn};

use crate::state::AppState;

/// Starts a loop that revalidates availability cache every 2 minutes.
#[allow(clippy::unused_async)] // tokio::spawn must be in async context
pub async fn spawn(app_state: AppState) {
    tokio::spawn(async move {
        info!("Starting availability cache revalidation job...");
        loop {
            let today = Utc::now().date_naive();

            for i in 0..30 {
                let date = today + Duration::days(i);
                if let Err(e) = app_state
                    .availability_cache_service
                    .update_for_date(date)
                    .await
                {
                    warn!("Failed to update cache for {date}: {e:?}");
                }
            }

            info!("Availability cache refresh cycle complete.");

            tokio::time::sleep(std::time::Duration::from_secs(120)).await; // Every 2 mins
        }
    });
}
