use bookr_backend::init;

/// # Main Entry Point
///
/// This is the main entry point of the backend.
///
/// It will load environment variables, initialize the logger, and start the server
/// by calling the [init::init] function.
#[tokio::main]
async fn main() {
    // Load environment variables from .env file
    dotenvy::dotenv().ok();

    // Initialize the logger (tracing)
    tracing_subscriber::fmt::init();

    // Start the server
    init::init().await;
}
