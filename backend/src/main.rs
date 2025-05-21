use bookr_backend::init::init;

/// Main entry point for the backend.
///
/// Initializes the logger and launches the server via [`init()`].
#[tokio::main]
async fn main() {
    // Initialize the logger (tracing)
    tracing_subscriber::fmt::init();

    // Start the backend server
    init().await;
}
