use bookr_backend::init::init;

/// Main entry point for the backend.
///
/// Initializes the logger and launches the server via [`init()`].
#[tokio::main]
async fn main() {
    // Initialize the logger (tracing)
    tracing_subscriber::fmt::init();

    // Start the backend server
    init().await.unwrap_or_else(|e| {
        tracing::error!("Backend terminated with error: {}", e);
        tracing::error!("Backtrace: \n{}", e.backtrace());
        tracing::error!(
            "Chain: \n{}",
            e.chain()
                .map(|e| format!("  - {}", e))
                .collect::<Vec<_>>()
                .join("\n")
        );
        std::process::exit(1);
    });
}
