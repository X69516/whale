use crate::error::ConfigError;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LogFormat {
    #[default]
    Pretty,
    Compact,
    Json,
}

impl LogFormat {
    /// Parses a log format name (`pretty`, `compact`, or `json`).
    pub fn parse(value: &str) -> Result<Self, ConfigError> {
        match value.trim().to_ascii_lowercase().as_str() {
            "pretty" => Ok(Self::Pretty),
            "compact" => Ok(Self::Compact),
            "json" => Ok(Self::Json),
            _ => Err(ConfigError::InvalidValue {
                field: "logging.format",
                reason: "unsupported log format (expected pretty, compact, or json)",
            }),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogConfig {
    pub level: String,
    pub format: LogFormat,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: LogFormat::Pretty,
        }
    }
}

impl LogConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        let valid_level = matches!(
            self.level.to_ascii_lowercase().as_str(),
            "trace" | "debug" | "info" | "warn" | "error"
        );

        if !valid_level {
            return Err(ConfigError::InvalidValue {
                field: "logging.level",
                reason: "unsupported log level",
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(LogConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_invalid_level() {
        let config = LogConfig {
            level: "verbose".to_string(),
            ..LogConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn accepts_all_supported_levels() {
        for level in ["trace", "debug", "info", "warn", "error"] {
            let config = LogConfig {
                level: level.to_string(),
                ..LogConfig::default()
            };

            assert!(config.validate().is_ok());
        }
    }

    #[test]
    fn parses_supported_log_formats() {
        assert_eq!(LogFormat::parse("pretty").unwrap(), LogFormat::Pretty);
        assert_eq!(LogFormat::parse("COMPACT").unwrap(), LogFormat::Compact);
        assert_eq!(LogFormat::parse(" json ").unwrap(), LogFormat::Json);
        assert!(LogFormat::parse("xml").is_err());
    }
}
