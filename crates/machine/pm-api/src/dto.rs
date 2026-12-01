//! The wire format, defined in one place so the contract is readable.

use serde::{Deserialize, Serialize};

/// The body of every failure: a code a program can match and a sentence a person can read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorDto {
    /// A short, stable code such as `bad_request`.
    pub error: String,
    /// What went wrong, in words.
    pub message: String,
}

impl ErrorDto {
    /// A failure with `code` and `message`.
    #[must_use]
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            error: code.to_owned(),
            message: message.into(),
        }
    }
}

/// The song now playing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NowPlayingDto {
    /// Its title.
    pub title: String,
    /// Who performs it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// How many parts it has.
    pub parts: usize,
}

/// What the app is doing, as far as this API says so far: the reply to a play.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateDto {
    /// The song now playing, if any.
    pub now_playing: Option<NowPlayingDto>,
}
