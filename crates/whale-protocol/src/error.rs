use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    UnsupportedVersion { received: u16, supported: u16 },

    InvalidMessage(&'static str),

    EmptyPayload,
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
        }
    }
}

impl std::error::Error for ProtocolError {}
