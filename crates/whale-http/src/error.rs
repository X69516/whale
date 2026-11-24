use std::io;

use crate::response::StatusCode;

/// Errors produced while validating limits or parsing/writing HTTP messages.
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("invalid HTTP limit configuration: {0}")]
    InvalidConfig(&'static str),

    #[error("connection closed before a complete HTTP request was received")]
    ConnectionClosed,

    #[error("request line exceeds limit of {limit} bytes")]
    RequestLineTooLong { limit: usize },

    #[error("request headers exceed limit of {limit} bytes")]
    HeaderTooLarge { limit: usize },

    #[error("request header count exceeds limit of {limit}")]
    TooManyHeaders { limit: usize },

    #[error("request body of {actual} bytes exceeds limit of {limit} bytes")]
    BodyTooLarge { actual: usize, limit: usize },

    #[error("unsupported or invalid HTTP method")]
    InvalidMethod,

    #[error("invalid HTTP request target")]
    InvalidTarget,

    #[error("unsupported HTTP version")]
    UnsupportedVersion,

    #[error("invalid HTTP header name")]
    InvalidHeaderName,

    #[error("invalid HTTP header value")]
    InvalidHeaderValue,

    #[error("invalid Content-Length header")]
    InvalidContentLength,

    #[error("ambiguous request framing (conflicting Content-Length or Transfer-Encoding)")]
    AmbiguousFraming,

    #[error("unsupported Transfer-Encoding")]
    UnsupportedTransferEncoding,

    #[error("malformed HTTP request: {0}")]
    MalformedRequest(&'static str),

    #[error("HTTP request timed out")]
    Timeout,

    #[error("HTTP I/O error: {0}")]
    Io(#[from] io::Error),
}

impl HttpError {
    /// Maps a protocol or limit error to an appropriate HTTP status code.
    pub const fn status_code(&self) -> StatusCode {
        match self {
            Self::RequestLineTooLong { .. } => StatusCode::URI_TOO_LONG,
            Self::HeaderTooLarge { .. } | Self::TooManyHeaders { .. } => {
                StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE
            }
            Self::BodyTooLarge { .. } => StatusCode::PAYLOAD_TOO_LARGE,
            Self::InvalidMethod => StatusCode::METHOD_NOT_ALLOWED,
            Self::UnsupportedVersion => StatusCode::HTTP_VERSION_NOT_SUPPORTED,
            Self::UnsupportedTransferEncoding => StatusCode::NOT_IMPLEMENTED,
            Self::Timeout => StatusCode::REQUEST_TIMEOUT,
            Self::InvalidTarget
            | Self::InvalidHeaderName
            | Self::InvalidHeaderValue
            | Self::InvalidContentLength
            | Self::AmbiguousFraming
            | Self::MalformedRequest(_)
            | Self::ConnectionClosed => StatusCode::BAD_REQUEST,
            Self::InvalidConfig(_) | Self::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}
