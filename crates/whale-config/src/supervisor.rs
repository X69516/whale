use std::time::Duration;

use crate::{
    error::ConfigError,
    validation::{validate_duration, validate_range},
};

#[derive(Debug, Clone)]
pub struct SupervisorConfig {
    pub max_workers: usize,
    pub worker_start_timeout: Duration,
    pub worker_shutdown_timeout: Duration,
    pub restart_limit: u32,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            max_workers: 64,
            worker_start_timeout: Duration::from_secs(30),
            worker_shutdown_timeout: Duration::from_secs(30),
            restart_limit: 5,
        }
    }
}

impl SupervisorConfig {
    /// Validates the supervisor configuration.
    pub fn validate(&self) -> Result<(), ConfigError> {
        validate_range("max_workers", self.max_workers as u64, 1, 4096)?;

        validate_duration(
            "worker_start_timeout",
            self.worker_start_timeout,
            Duration::from_secs(1),
            Duration::from_secs(300),
        )?;

        validate_duration(
            "worker_shutdown_timeout",
            self.worker_shutdown_timeout,
            Duration::from_secs(1),
            Duration::from_secs(300),
        )?;

        validate_range("restart_limit", u64::from(self.restart_limit), 0, 100)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(SupervisorConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_zero_workers() {
        let config = SupervisorConfig {
            max_workers: 0,
            ..SupervisorConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_too_many_workers() {
        let config = SupervisorConfig {
            max_workers: 4097,
            ..SupervisorConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_zero_start_timeout() {
        let config = SupervisorConfig {
            worker_start_timeout: Duration::ZERO,
            ..SupervisorConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_zero_shutdown_timeout() {
        let config = SupervisorConfig {
            worker_shutdown_timeout: Duration::ZERO,
            ..SupervisorConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_excessive_restart_limit() {
        let config = SupervisorConfig {
            restart_limit: 101,
            ..SupervisorConfig::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn allows_zero_restart_limit() {
        let config = SupervisorConfig {
            restart_limit: 0,
            ..SupervisorConfig::default()
        };

        assert!(config.validate().is_ok());
    }
}
