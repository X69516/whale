#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

use std::fmt;

use tracing_subscriber::EnvFilter;
use whale_config::{ConfigError, LogConfig, LogFormat};

/// Errors produced while configuring or initializing Whale logging.
#[derive(Debug)]
pub enum LoggingError {
    /// The provided logging configuration failed validation.
    InvalidConfig(ConfigError),
    /// The configured or environment log filter could not be parsed.
    InvalidFilter { level: String, reason: String },
    /// The global tracing subscriber could not be registered.
    SubscriberInitFailed(String),
}

impl fmt::Display for LoggingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfig(error) => write!(f, "invalid logging configuration: {error}"),
            Self::InvalidFilter { level, reason } => {
                write!(f, "invalid log filter '{level}': {reason}")
            }
            Self::SubscriberInitFailed(reason) => {
                write!(f, "failed to initialize logging subscriber: {reason}")
            }
        }
    }
}

impl std::error::Error for LoggingError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidConfig(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ConfigError> for LoggingError {
    fn from(error: ConfigError) -> Self {
        Self::InvalidConfig(error)
    }
}

/// Builds a validated [`EnvFilter`] from `RUST_LOG` or the provided [`LogConfig`].
pub fn build_env_filter(config: &LogConfig) -> Result<EnvFilter, LoggingError> {
    config.validate()?;

    if let Ok(env_filter) = EnvFilter::try_from_default_env() {
        return Ok(env_filter);
    }

    EnvFilter::try_new(&config.level).map_err(|error| LoggingError::InvalidFilter {
        level: config.level.clone(),
        reason: error.to_string(),
    })
}

/// Initializes the global tracing subscriber according to `config`.
///
/// If `RUST_LOG` is set in the environment, its directive takes precedence over
/// `config.level`, while `config.format` controls the output formatter.
pub fn init(config: &LogConfig) -> Result<(), LoggingError> {
    let filter = build_env_filter(config)?;

    let result = match config.format {
        LogFormat::Pretty => tracing_subscriber::fmt()
            .with_env_filter(filter)
            .pretty()
            .try_init(),
        LogFormat::Compact => tracing_subscriber::fmt()
            .with_env_filter(filter)
            .compact()
            .try_init(),
        LogFormat::Json => tracing_subscriber::fmt()
            .with_env_filter(filter)
            .json()
            .try_init(),
    };

    result.map_err(|error| LoggingError::SubscriberInitFailed(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_filter_for_valid_config() {
        let config = LogConfig::default();

        assert!(build_env_filter(&config).is_ok());
    }

    #[test]
    fn rejects_invalid_logging_config() {
        let config = LogConfig {
            level: "verbose".to_string(),
            format: LogFormat::Pretty,
        };

        assert!(matches!(
            build_env_filter(&config),
            Err(LoggingError::InvalidConfig(_))
        ));
    }

    #[test]
    fn supports_all_configured_formats() {
        for format in [LogFormat::Pretty, LogFormat::Compact, LogFormat::Json] {
            let config = LogConfig {
                level: "debug".to_string(),
                format,
            };

            assert!(build_env_filter(&config).is_ok());
        }
    }
}
