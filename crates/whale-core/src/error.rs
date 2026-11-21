use std::fmt;

/// Common result type used throughout Whale.
pub type WhaleResult<T> = Result<T, WhaleError>;

/// Stable machine-readable error identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    InvalidState,
    InvalidInput,
    ResourceUnavailable,
    Internal,
}

impl ErrorCode {
    /// Returns the stable string representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidState => "invalid_state",
            Self::InvalidInput => "invalid_input",
            Self::ResourceUnavailable => "resource_unavailable",
            Self::Internal => "internal",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Core error type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhaleError {
    InvalidState {
        component: &'static str,
        state: &'static str,
        operation: &'static str,
    },

    InvalidInput {
        field: &'static str,
        reason: &'static str,
    },

    ResourceUnavailable {
        resource: &'static str,
    },

    Internal {
        component: &'static str,
        reason: &'static str,
    },
}

impl WhaleError {
    /// Returns the machine-readable error code.
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidState { .. } => ErrorCode::InvalidState,
            Self::InvalidInput { .. } => ErrorCode::InvalidInput,
            Self::ResourceUnavailable { .. } => ErrorCode::ResourceUnavailable,
            Self::Internal { .. } => ErrorCode::Internal,
        }
    }

    /// Returns the component associated with the error, if available.
    pub const fn component(&self) -> Option<&'static str> {
        match self {
            Self::InvalidState { component, .. } | Self::Internal { component, .. } => {
                Some(component)
            }

            Self::InvalidInput { .. } | Self::ResourceUnavailable { .. } => None,
        }
    }
}

impl fmt::Display for WhaleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidState {
                component,
                state,
                operation,
            } => write!(
                f,
                "invalid state: component '{component}' \
                 cannot perform '{operation}' while in '{state}'"
            ),

            Self::InvalidInput { field, reason } => {
                write!(f, "invalid input '{field}': {reason}")
            }

            Self::ResourceUnavailable { resource } => {
                write!(f, "resource unavailable: {resource}")
            }

            Self::Internal { component, reason } => {
                write!(f, "internal error in '{component}': {reason}")
            }
        }
    }
}

impl std::error::Error for WhaleError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_state_has_correct_code() {
        let error = WhaleError::InvalidState {
            component: "serverd",
            state: "stopped",
            operation: "start",
        };

        assert_eq!(error.code(), ErrorCode::InvalidState);
        assert_eq!(error.code().as_str(), "invalid_state");
    }

    #[test]
    fn invalid_input_has_correct_code() {
        let error = WhaleError::InvalidInput {
            field: "port",
            reason: "out of range",
        };

        assert_eq!(error.code(), ErrorCode::InvalidInput);
        assert_eq!(error.component(), None);
    }

    #[test]
    fn resource_unavailable_has_correct_code() {
        let error = WhaleError::ResourceUnavailable {
            resource: "tcp_listener",
        };

        assert_eq!(error.code(), ErrorCode::ResourceUnavailable);
        assert_eq!(error.component(), None);
    }

    #[test]
    fn internal_error_has_correct_code() {
        let error = WhaleError::Internal {
            component: "supervisord",
            reason: "unexpected failure",
        };

        assert_eq!(error.code(), ErrorCode::Internal);
        assert_eq!(error.component(), Some("supervisord"));
    }

    #[test]
    fn error_display_is_preserved() {
        let error = WhaleError::InvalidInput {
            field: "port",
            reason: "out of range",
        };

        assert_eq!(error.to_string(), "invalid input 'port': out of range");
    }

    #[test]
    fn error_code_display_is_stable() {
        assert_eq!(ErrorCode::InvalidState.to_string(), "invalid_state");
    }
}
