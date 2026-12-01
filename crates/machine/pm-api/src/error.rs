//! Every failure a route can answer, and the one JSON shape it answers with.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::dto::ErrorDto;
use crate::machine::ControlError;

/// A route's result.
pub type ApiResult<T> = Result<T, ApiError>;

/// What went wrong with a request.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// The request itself is wrong: a field missing, a body that does not parse.
    #[error("{0}")]
    BadRequest(String),
    /// The request was refused before it was read: it came from a page or another machine.
    #[error("{0}")]
    Forbidden(String),
    /// No such route.
    #[error("{0}")]
    NotFound(String),
    /// The body is larger than the route takes.
    #[error("{0}")]
    TooLarge(String),
    /// The app read the request and would not do it.
    #[error("{0}")]
    Rejected(String),
    /// The app cannot do it now.
    #[error("{0}")]
    Unavailable(String),
    /// Our bug.
    #[error("{0}")]
    Internal(String),
}

impl ApiError {
    /// The HTTP status it answers with.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::TooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Rejected(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// The code in the body, for a program to match.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "bad_request",
            Self::Forbidden(_) => "forbidden",
            Self::NotFound(_) => "not_found",
            Self::TooLarge(_) => "too_large",
            Self::Rejected(_) => "rejected",
            Self::Unavailable(_) => "unavailable",
            Self::Internal(_) => "internal",
        }
    }
}

impl From<ControlError> for ApiError {
    fn from(error: ControlError) -> Self {
        match error {
            ControlError::Rejected(why) => Self::Rejected(why),
            ControlError::Unavailable(why) => Self::Unavailable(why),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        if status.is_server_error() {
            tracing::error!(error = %self, "request failed");
        } else {
            tracing::debug!(error = %self, code = self.code(), "request rejected");
        }
        (status, Json(ErrorDto::new(self.code(), self.to_string()))).into_response()
    }
}
