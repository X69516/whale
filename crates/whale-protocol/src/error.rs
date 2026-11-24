use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    UnsupportedVersion { received: u16, supported: u16 },
    InvalidMessage(&'static str),
    EmptyPayload,
    PayloadTooLarge { actual: usize, maximum: usize },
    InvalidMagic,
    InvalidMessageKind(u8),
    DisallowedMessageKind(u8),
    UnexpectedSender { expected: u64, actual: u64 },
    TruncatedFrame,
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion {
                received,
                supported,
            } => {
                write!(
                    f,
                    "unsupported protocol version: received {received}, supported {supported}"
                )
            }
            Self::InvalidMessage(reason) => {
                write!(f, "invalid protocol message: {reason}")
            }
            Self::EmptyPayload => {
                write!(f, "protocol message payload cannot be empty")
            }
            Self::PayloadTooLarge { actual, maximum } => {
                write!(f, "payload too large: {actual} bytes, maximum {maximum}")
            }
            Self::InvalidMagic => write!(f, "invalid protocol magic bytes"),
            Self::InvalidMessageKind(kind) => {
                write!(f, "unknown protocol message kind: {kind}")
            }
            Self::DisallowedMessageKind(kind) => {
                write!(f, "protocol message kind {kind} is not permitted")
            }
            Self::UnexpectedSender { expected, actual } => {
                write!(
                    f,
                    "unexpected message sender: expected {expected}, got {actual}"
                )
            }
            Self::TruncatedFrame => write!(f, "protocol frame is truncated"),
        }
    }
}

impl std::error::Error for ProtocolError {}
