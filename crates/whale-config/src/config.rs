use crate::{error::ConfigError, server::ServerConfig, supervisor::SupervisorConfig};

/// Root configuration for the Whale runtime.
///
/// Contains configuration for all currently implemented
/// runtime services.
#[derive(Debug, Clone, Default)]
pub struct WhaleConfig {
    pub server: ServerConfig,
    pub supervisor: SupervisorConfig,
}

impl WhaleConfig {
    /// Validates all runtime configuration sections.
    pub fn validate(&self) -> Result<(), ConfigError> {
        self.server.validate()?;
        self.supervisor.validate()?;

        Ok(())
    }

    /// Creates a configuration using default values.
    pub fn new() -> Self {
        Self::default()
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
}
