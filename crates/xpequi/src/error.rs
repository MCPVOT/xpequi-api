//! Error types returned by the Pequi client.

/// Errors returned by the Pequi API client.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The API answered with a non-2xx status.
    #[error("Pequi API error (HTTP {status}): {message}")]
    Api {
        /// HTTP status code returned by the API.
        status: u16,
        /// Human-readable message extracted from the API error body.
        message: String,
        /// Raw response body returned by the API.
        body: String,
    },

    /// Transport-level error (connection, timeout, TLS, etc.).
    #[error("HTTP transport error: {0}")]
    Http(#[from] reqwest::Error),

    /// The response body was not valid JSON for the requested type.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Invalid client configuration (missing API key, bad base URL, ...).
    #[error("configuration error: {0}")]
    Config(String),
}
