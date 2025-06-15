//! API Response Types.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

/// Represents a successful API response containing data of type `T`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ApiSuccessResponse<T>
where
    T: Serialize,
{
    data: T,
}

/// Represents an error response for the API, containing an optional message and a status code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ApiErrorResponse {
    message: Option<String>,
    #[serde(rename = "code")]
    status: u16,
}

impl<T> ApiSuccessResponse<T>
where
    T: Serialize,
{
    /// Sends a successful API response with the provided data.
    pub const fn send(data: T) -> Self {
        Self { data }
    }
}

impl ApiErrorResponse {
    /// Sends an error response with the specified status code and an optional message.
    #[must_use]
    pub fn send(status: u16, message: Option<String>) -> Response {
        Self { message, status }.into_response()
    }
}

impl IntoResponse for ApiErrorResponse {
    fn into_response(self) -> Response {
        (
            StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            Json(self),
        )
            .into_response()
    }
}
