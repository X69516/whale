use std::fmt;

/// Errors produced by the audit subsystem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditError {
    SinkUnavailable {
        sink: &'static str,
    },

    WriteFailed {
        sink: &'static str,
        reason: &'static str,
    },
}

impl fmt::Display for AuditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SinkUnavailable { sink } => {
                write!(f, "audit sink unavailable: {sink}")
            }

            Self::WriteFailed { sink, reason } => {
                write!(f, "audit write failed in '{sink}': {reason}")
            }
        }
    }
}

impl std::error::Error for AuditError {}
