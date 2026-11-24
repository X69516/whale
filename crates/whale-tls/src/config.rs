use std::{path::PathBuf, time::Duration};

use crate::error::TlsError;

/// Minimum supported TLS protocol version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TlsVersion {
    /// Allow TLS 1.2 and TLS 1.3.
    #[default]
    Tls12,
    /// Require TLS 1.3 only.
    Tls13,
}

/// Configuration for the Whale TLS listener.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsConfig {
    pub cert_path: PathBuf,
    pub key_path: PathBuf,
    pub min_version: TlsVersion,
    pub handshake_timeout: Duration,
    pub alpn_protocols: Vec<Vec<u8>>,
}

impl Default for TlsConfig {
    fn default() -> Self {
        Self {
            cert_path: PathBuf::new(),
            key_path: PathBuf::new(),
            min_version: TlsVersion::Tls12,
            handshake_timeout: Duration::from_secs(10),
            alpn_protocols: vec![b"http/1.1".to_vec()],
        }
    }
}

impl TlsConfig {
    /// Validates TLS configuration paths and handshake timing bounds.
    pub fn validate(&self) -> Result<(), TlsError> {
        if self.cert_path.as_os_str().is_empty() {
            return Err(TlsError::InvalidConfig("cert_path cannot be empty"));
        }

        if self.key_path.as_os_str().is_empty() {
            return Err(TlsError::InvalidConfig("key_path cannot be empty"));
        }

        if self.handshake_timeout.is_zero() {
            return Err(TlsError::InvalidConfig(
                "handshake_timeout must be greater than zero",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_cert_path() {
        let config = TlsConfig {
            key_path: PathBuf::from("key.pem"),
            ..TlsConfig::default()
        };

        assert!(matches!(config.validate(), Err(TlsError::InvalidConfig(_))));
    }

    #[test]
    fn rejects_empty_key_path() {
        let config = TlsConfig {
            cert_path: PathBuf::from("cert.pem"),
            ..TlsConfig::default()
        };

        assert!(matches!(config.validate(), Err(TlsError::InvalidConfig(_))));
    }

    #[test]
    fn rejects_zero_handshake_timeout() {
        let config = TlsConfig {
            cert_path: PathBuf::from("cert.pem"),
            key_path: PathBuf::from("key.pem"),
            handshake_timeout: Duration::ZERO,
            ..TlsConfig::default()
        };

        assert!(matches!(config.validate(), Err(TlsError::InvalidConfig(_))));
    }

    #[test]
    fn accepts_valid_config() {
        let config = TlsConfig {
            cert_path: PathBuf::from("cert.pem"),
            key_path: PathBuf::from("key.pem"),
            ..TlsConfig::default()
        };

        assert!(config.validate().is_ok());
    }
}
