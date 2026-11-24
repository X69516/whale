use std::env;

use crate::{
    error::ConfigError,
    logging::{LogConfig, LogFormat},
    server::ServerConfig,
    supervisor::SupervisorConfig,
};

/// Root configuration for the Whale runtime.
#[derive(Debug, Clone, Default)]
pub struct WhaleConfig {
    pub server: ServerConfig,
    pub supervisor: SupervisorConfig,
    pub logging: LogConfig,
}

impl WhaleConfig {
    /// Validates all runtime configuration sections.
    pub fn validate(&self) -> Result<(), ConfigError> {
        self.server.validate()?;
        self.supervisor.validate()?;
        self.logging.validate()?;

        Ok(())
    }

    /// Creates a configuration using default values.
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads configuration from environment variables with defaults for unset values.
    ///
    /// Supported variables:
    /// - `WHALE_LISTEN_ADDR`
    /// - `WHALE_MAX_CONNECTIONS`
    /// - `WHALE_TLS_CERT_PATH`
    /// - `WHALE_TLS_KEY_PATH`
    /// - `WHALE_LOG_LEVEL`
    /// - `WHALE_LOG_FORMAT`
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_env_with(|key| env::var(key).ok())
    }

    /// Loads configuration using a custom environment variable lookup function.
    pub fn from_env_with<F>(mut get_var: F) -> Result<Self, ConfigError>
    where
        F: FnMut(&str) -> Option<String>,
    {
        let mut config = Self::default();

        if let Some(addr) = get_var("WHALE_LISTEN_ADDR") {
            config.server.listen_addr = addr;
        }

        if let Some(max_connections) = get_var("WHALE_MAX_CONNECTIONS") {
            config.server.max_connections =
                max_connections
                    .parse::<usize>()
                    .map_err(|_| ConfigError::InvalidValue {
                        field: "server.max_connections",
                        reason: "expected positive integer in WHALE_MAX_CONNECTIONS",
                    })?;
        }

        if let Some(cert_path) = get_var("WHALE_TLS_CERT_PATH") {
            config.server.tls_cert_path = Some(cert_path);
        }

        if let Some(key_path) = get_var("WHALE_TLS_KEY_PATH") {
            config.server.tls_key_path = Some(key_path);
        }

        if let Some(level) = get_var("WHALE_LOG_LEVEL") {
            config.logging.level = level;
        }

        if let Some(format) = get_var("WHALE_LOG_FORMAT") {
            config.logging.format = LogFormat::parse(&format)?;
        }

        config.validate()?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(WhaleConfig::default().validate().is_ok());
    }

    #[test]
    fn new_config_is_valid() {
        assert!(WhaleConfig::new().validate().is_ok());
    }

    #[test]
    fn validates_server_configuration() {
        let config = WhaleConfig {
            server: ServerConfig {
                max_connections: 0,
                ..ServerConfig::default()
            },
            ..WhaleConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn validates_supervisor_configuration() {
        let config = WhaleConfig {
            supervisor: SupervisorConfig {
                max_workers: 0,
                ..SupervisorConfig::default()
            },
            ..WhaleConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn validates_logging_configuration() {
        let config = WhaleConfig {
            logging: LogConfig {
                level: "verbose".to_string(),
                ..LogConfig::default()
            },
            ..WhaleConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn loads_overrides_from_env_lookup() {
        let config = WhaleConfig::from_env_with(|key| match key {
            "WHALE_LISTEN_ADDR" => Some("127.0.0.1:9090".to_string()),
            "WHALE_MAX_CONNECTIONS" => Some("256".to_string()),
            "WHALE_LOG_LEVEL" => Some("debug".to_string()),
            "WHALE_LOG_FORMAT" => Some("json".to_string()),
            _ => None,
        })
        .unwrap();

        assert_eq!(config.server.listen_addr, "127.0.0.1:9090");
        assert_eq!(config.server.max_connections, 256);
        assert_eq!(config.logging.level, "debug");
        assert_eq!(config.logging.format, LogFormat::Json);
    }

    #[test]
    fn rejects_invalid_env_max_connections() {
        let result = WhaleConfig::from_env_with(|key| match key {
            "WHALE_MAX_CONNECTIONS" => Some("not-a-number".to_string()),
            _ => None,
        });

        assert!(result.is_err());
    }
}
