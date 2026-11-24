use std::net::SocketAddr;
use std::time::Duration;

use crate::{
    error::ConfigError,
    validation::{validate_duration, validate_non_empty, validate_range},
};

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub listen_addr: String,
    pub max_connections: usize,
    pub connection_timeout: Duration,
    pub shutdown_timeout: Duration,
    pub tls_cert_path: Option<String>,
    pub tls_key_path: Option<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen_addr: "127.0.0.1:8080".to_string(),
            max_connections: 1024,
            connection_timeout: Duration::from_secs(30),
            shutdown_timeout: Duration::from_secs(30),
            tls_cert_path: None,
            tls_key_path: None,
        }
    }
}

impl ServerConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        validate_non_empty("listen_addr", &self.listen_addr)?;

        self.listen_addr
            .parse::<SocketAddr>()
            .map_err(|_| ConfigError::InvalidValue {
                field: "listen_addr",
                reason: "invalid socket address",
            })?;

        validate_range("max_connections", self.max_connections as u64, 1, 100_000)?;

        validate_duration(
            "connection_timeout",
            self.connection_timeout,
            Duration::from_secs(1),
            Duration::from_secs(3600),
        )?;

        validate_duration(
            "shutdown_timeout",
            self.shutdown_timeout,
            Duration::from_secs(1),
            Duration::from_secs(300),
        )?;

        match (&self.tls_cert_path, &self.tls_key_path) {
            (Some(cert), Some(key)) => {
                validate_non_empty("tls_cert_path", cert)?;
                validate_non_empty("tls_key_path", key)?;
            }
            (Some(_), None) => {
                return Err(ConfigError::MissingValue {
                    field: "tls_key_path",
                });
            }
            (None, Some(_)) => {
                return Err(ConfigError::MissingValue {
                    field: "tls_cert_path",
                });
            }
            (None, None) => {}
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(ServerConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_invalid_address() {
        let config = ServerConfig {
            listen_addr: "invalid-address".to_string(),
            ..ServerConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_zero_connections() {
        let config = ServerConfig {
            max_connections: 0,
            ..ServerConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_zero_connection_timeout() {
        let config = ServerConfig {
            connection_timeout: Duration::ZERO,
            ..ServerConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_zero_shutdown_timeout() {
        let config = ServerConfig {
            shutdown_timeout: Duration::ZERO,
            ..ServerConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_partial_tls_configuration() {
        let only_cert = ServerConfig {
            tls_cert_path: Some("/etc/whale/cert.pem".to_string()),
            ..ServerConfig::default()
        };
        assert!(only_cert.validate().is_err());

        let both = ServerConfig {
            tls_cert_path: Some("/etc/whale/cert.pem".to_string()),
            tls_key_path: Some("/etc/whale/key.pem".to_string()),
            ..ServerConfig::default()
        };
        assert!(both.validate().is_ok());
    }
}
