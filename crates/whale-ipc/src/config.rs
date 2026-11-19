use std::time::Duration;

use crate::error::{IpcError, IpcResult};

#[derive(Debug, Clone)]
pub struct IpcConfig {
    pub max_frame_size: usize,
    pub operation_timeout: Duration,
}

impl Default for IpcConfig {
    fn default() -> Self {
        Self {
            max_frame_size: 1024 * 1024,
            operation_timeout: Duration::from_secs(10),
        }
    }
}

impl IpcConfig {
    pub fn validate(&self) -> IpcResult<()> {
        if self.max_frame_size == 0 {
            return Err(IpcError::InvalidConfiguration(
                "max_frame_size must be greater than zero",
            ));
        }

        if self.max_frame_size > u32::MAX as usize {
            return Err(IpcError::InvalidConfiguration(
                "max_frame_size exceeds protocol frame limit",
            ));
        }

        if self.operation_timeout.is_zero() {
            return Err(IpcError::InvalidConfiguration(
                "operation_timeout must be greater than zero",
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(IpcConfig::default().validate().is_ok());
    }

    #[test]
    fn rejects_zero_frame_size() {
        let config = IpcConfig {
            max_frame_size: 0,
            ..Default::default()
        };

        assert!(config.validate().is_err());
    }

    #[test]
    fn rejects_zero_timeout() {
        let config = IpcConfig {
            operation_timeout: Duration::ZERO,
            ..Default::default()
        };

        assert!(config.validate().is_err());
    }
}
