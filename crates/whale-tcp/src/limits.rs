use std::time::Duration;

/// Hardening and resource limits for the TCP listener.
#[derive(Debug, Clone)]
pub struct TcpLimits {
    pub max_connections: usize,
    pub connection_timeout: Duration,
    pub shutdown_timeout: Duration,
    pub nodelay: bool,
}

impl Default for TcpLimits {
    fn default() -> Self {
        Self {
            max_connections: 1024,
            connection_timeout: Duration::from_secs(30),
            shutdown_timeout: Duration::from_secs(10),
            nodelay: true,
        }
    }
}

impl TcpLimits {
    /// Validates that all configured limits are strictly positive.
    pub fn validate(&self) -> std::io::Result<()> {
        if self.max_connections == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "max_connections must be greater than zero",
            ));
        }

        if self.connection_timeout.is_zero() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "connection_timeout must be greater than zero",
            ));
        }

        if self.shutdown_timeout.is_zero() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "shutdown_timeout must be greater than zero",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_limits_are_valid() {
        assert!(TcpLimits::default().validate().is_ok());
    }

    #[test]
    fn rejects_zero_max_connections() {
        let limits = TcpLimits {
            max_connections: 0,
            ..TcpLimits::default()
        };

        assert!(limits.validate().is_err());
    }

    #[test]
    fn rejects_zero_connection_timeout() {
        let limits = TcpLimits {
            connection_timeout: Duration::ZERO,
            ..TcpLimits::default()
        };

        assert!(limits.validate().is_err());
    }

    #[test]
    fn rejects_zero_shutdown_timeout() {
        let limits = TcpLimits {
            shutdown_timeout: Duration::ZERO,
            ..TcpLimits::default()
        };

        assert!(limits.validate().is_err());
    }
}
