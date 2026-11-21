use std::fmt;

/// Stable machine-readable configuration error identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConfigErrorCode {
    MissingValue,
    InvalidValue,
    OutOfRange,
}

impl ConfigErrorCode {
    /// Returns the stable string representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MissingValue => "missing_value",
            Self::InvalidValue => "invalid_value",
            Self::OutOfRange => "out_of_range",
        }
    }
}

impl fmt::Display for ConfigErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Errors produced while loading or validating Whale configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    MissingValue {
        field: &'static str,
    },

    InvalidValue {
        field: &'static str,
        reason: &'static str,
    },

    OutOfRange {
        field: &'static str,
        min: u64,
        max: u64,
    },
}

impl ConfigError {
    /// Returns the machine-readable error code.
    pub const fn code(&self) -> ConfigErrorCode {
        match self {
            Self::MissingValue { .. } => ConfigErrorCode::MissingValue,
            Self::InvalidValue { .. } => ConfigErrorCode::InvalidValue,
            Self::OutOfRange { .. } => ConfigErrorCode::OutOfRange,
        }
    }

    /// Returns the configuration field associated with the error.
    pub const fn field(&self) -> &'static str {
        match self {
            Self::MissingValue { field }
            | Self::InvalidValue { field, .. }
            | Self::OutOfRange { field, .. } => field,
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingValue { field } => {
                write!(f, "missing configuration value: {field}")
            }

            Self::InvalidValue { field, reason } => {
                write!(f, "invalid configuration value '{field}': {reason}")
            }

            Self::OutOfRange { field, min, max } => {
                write!(
                    f,
                    "configuration value '{field}' must be between {min} and {max}"
                )
            }
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_value_has_correct_code() {
        let error = ConfigError::MissingValue {
            field: "listen_addr",
        };

        assert_eq!(error.code(), ConfigErrorCode::MissingValue);
        assert_eq!(error.field(), "listen_addr");
    }

    #[test]
    fn invalid_value_has_correct_code() {
        let error = ConfigError::InvalidValue {
            field: "port",
            reason: "invalid port",
        };

        assert_eq!(error.code(), ConfigErrorCode::InvalidValue);
        assert_eq!(error.field(), "port");
    }

    #[test]
    fn out_of_range_has_correct_code() {
        let error = ConfigError::OutOfRange {
            field: "max_connections",
            min: 1,
            max: 1000,
        };

        assert_eq!(error.code(), ConfigErrorCode::OutOfRange);
        assert_eq!(error.field(), "max_connections");
    }

    #[test]
    fn error_code_has_stable_representation() {
        assert_eq!(ConfigErrorCode::MissingValue.as_str(), "missing_value");
        assert_eq!(ConfigErrorCode::InvalidValue.as_str(), "invalid_value");
        assert_eq!(ConfigErrorCode::OutOfRange.as_str(), "out_of_range");
    }

    #[test]
    fn display_preserves_existing_format() {
        let error = ConfigError::MissingValue {
            field: "listen_addr",
        };

        assert_eq!(
            error.to_string(),
            "missing configuration value: listen_addr"
        );
    }
}
