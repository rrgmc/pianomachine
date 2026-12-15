//! Every failure a route can answer, and the one JSON shape it answers with.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use crate::dto::ErrorDto;
use crate::machine::ControlError;

/// A route's result.
pub type ApiResult<T> = Result<T, ApiError>;

/// What went wrong with a request.
///
/// **A refusal travels as a code, and whoever shows it writes the sentence**, as in `km-api`: the
/// page says each code in the app's language, and only [`ApiError::Rejected`]'s sentence, which is
/// the app's own and already in its language, is shown as it comes.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// The request itself is wrong: a field missing, a body that does not parse.
    #[error("{0}")]
    BadRequest(String),
    /// From the network without the code.
    #[error("the code is needed")]
    CodeNeeded,
    /// From the network with a code that is not the app's.
    #[error("that is not the code")]
    WrongCode,
    /// Too many wrong codes lately, from this address or from everywhere.
    #[error("too many wrong codes; try again in a minute")]
    TooManyTries,
    /// The request was refused before it was read: it came from another site's page, or named a
    /// host that is not this device.
    #[error("{0}")]
    Forbidden(String),
    /// A control only the app's own screen may press: one that picks a file or a folder on the
    /// app's machine, changes who can reach the API, or opens something on the app's screen
    /// ([`crate::dto::only_on_the_apps_screen`]).
    #[error("{0}")]
    LocalOnly(String),
    /// No such route.
    #[error("{0}")]
    NotFound(String),
    /// A file of a kind the route does not take.
    #[error("{0}")]
    NotTaken(String),
    /// The body is larger than the route takes.
    #[error("{0}")]
    TooLarge(String),
    /// What the request names is not there: a panel or a control.
    #[error("{0}")]
    Unknown(String),
    /// No song is open, and the request is about the song open.
    #[error("no song is open")]
    NoSong,
    /// The app read the request and would not do it: its sentence.
    #[error("{0}")]
    Rejected(String),
    /// The app cannot do it now.
    #[error("{0}")]
    Unavailable(String),
    /// A song library wants its read password, or was given a wrong one: the app's sentence
    /// says which, and a page shows it as it comes, with a box for the password.
    #[error("{0}")]
    PasswordNeeded(String),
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
            Self::CodeNeeded | Self::WrongCode => StatusCode::UNAUTHORIZED,
            Self::TooManyTries => StatusCode::TOO_MANY_REQUESTS,
            Self::Forbidden(_) | Self::LocalOnly(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::NotTaken(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::TooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Unknown(_) => StatusCode::NOT_FOUND,
            Self::NoSong => StatusCode::CONFLICT,
            Self::Rejected(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::PasswordNeeded(_) => StatusCode::FORBIDDEN,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// The code in the body, for a program to match.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::BadRequest(_) => "bad_request",
            Self::CodeNeeded => "code_needed",
            Self::WrongCode => "wrong_code",
            Self::TooManyTries => "too_many_tries",
            Self::Forbidden(_) => "forbidden",
            Self::LocalOnly(_) => "local_only",
            Self::NotFound(_) => "not_found",
            Self::NotTaken(_) => "not_taken",
            Self::TooLarge(_) => "too_large",
            Self::Unknown(_) => "unknown",
            Self::NoSong => "no_song",
            Self::Rejected(_) => "rejected",
            Self::Unavailable(_) => "unavailable",
            Self::PasswordNeeded(_) => "password_needed",
            Self::Internal(_) => "internal",
        }
    }

    /// Every code, for a client to say each one: the tests hold it to [`ApiError::code`].
    pub const CODES: &'static [&'static str] = &[
        "bad_request",
        "code_needed",
        "wrong_code",
        "too_many_tries",
        "forbidden",
        "local_only",
        "not_found",
        "not_taken",
        "too_large",
        "unknown",
        "no_song",
        "rejected",
        "unavailable",
        "password_needed",
        "internal",
    ];
}

impl From<ControlError> for ApiError {
    fn from(error: ControlError) -> Self {
        match error {
            ControlError::Rejected(why) => Self::Rejected(why),
            ControlError::Unknown(what) => Self::Unknown(what),
            ControlError::NoSong => Self::NoSong,
            ControlError::Unavailable(why) => Self::Unavailable(why),
            ControlError::PasswordNeeded(why) => Self::PasswordNeeded(why),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        if status.is_server_error() {
            tracing::error!(error = %self, "request failed");
        } else {
            tracing::debug!(error = %self, code = self.code(), "request refused");
        }
        (status, Json(ErrorDto::new(self.code(), self.to_string()))).into_response()
    }
}
