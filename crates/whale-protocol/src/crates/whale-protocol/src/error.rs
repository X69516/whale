
use std::fmt;

/// Protocol validation errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    UnsupportedVersion {
        major: u16,
        minor: u16,
        patch: u16,
    },

    InvalidRequestId,

    InvalidMessage,

    EmptyReason,
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion {
                major,
                minor,
                patch,
            } => {
                write!(
                    f,
                    "unsupported protocol version: {major}.{minor}.{patch}"
                )
            }

            Self::InvalidRequestId => {
                write!(f, "invalid request identifier")
            }

            Self::InvalidMessage => {
                write!(f, "invalid protocol message")
            }

            Self::EmptyReason => {
                write!(f, "failure reason cannot be empty")
            }
        }
    }
}

impl std::error::Error for ProtocolError {}

