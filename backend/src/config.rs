//! Configuration for the backend.
//!
//! Loads settings from environment variables into a global `Config` instance.

use std::sync::LazyLock;

use dotenvy::dotenv;
use serde::Deserialize;

/// Lazily initialized global configuration.
///
/// Loads all backend settings from environment variables at runtime.
/// Use this to access configuration throughout the backend.
pub static GLOBAL_CONFIG: LazyLock<Config> = LazyLock::new(Config::from_env);

/// Backend configuration loaded from environment variables.
#[derive(Debug, Deserialize)]
pub struct Config {
    /// Address of the server
    ///
    /// e.g. `127.0.0.1:3000` or `0.0.0.0:80`
    pub addr: String,

    /// Database URL/Path/Connection String
    ///
    /// e.g. `sqlite://path/to/database.db`
    /// or `postgres://user:password@localhost:5432/database`
    pub database_url: String,

    /// Swagger UI enabled?
    ///
    /// Should be disabled in production. Will warn if enabled in release mode.
    pub swagger_ui_docs: bool,
}

impl Config {
    /// Loads configuration from environment variables.
    ///
    /// # Returns
    /// A `Config` instance populated with values from environment variables.
    ///
    /// # Panics
    /// Panics if required variables are missing or invalid.
    fn from_env() -> Self {
        dotenv().ok();
        envy::from_env().expect("Failed to load configuration from environment variables")
    }
}
