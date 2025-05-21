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
    /// Host server as HTTP or HTTPS
    pub http_option: HttpOptions,
    /// IP address of the server
    ///
    /// e.g. `127.0.0.1` or `0.0.0.0`
    pub ip_addr: String,
    /// Port the server will listen on
    ///
    /// e.g. `8080`, `443`, etc.
    pub http_port: u16,

    /// HTTPS certificate path
    ///
    /// e.g. `path/to/certificate.pem`
    pub https_cert_path: String,
    /// HTTPS key path
    ///
    /// e.g. `path/to/key.pem`
    pub https_key_path: String,

    /// Database URL/Path/Connection String
    ///
    /// e.g. `sqlite://path/to/database.db`
    /// or `postgres://user:password@localhost:5432/database`
    pub database_url: String,
}

/// Defines the HTTP mode for the server (http, https, etc.).
///
/// Note: Use lowercase values in the `.env` file. Example:
/// ```env
/// HTTP_OPTION=http
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HttpOptions {
    /// Host the server using only HTTP.
    Http,
    /// Host the server using only HTTPS.
    Https,
    /// Host the server using both HTTP and HTTPS.
    HttpAndHttps,
    /// Host the server using only HTTPS, redirecting HTTP to HTTPS.
    HttpsRedirect,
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
