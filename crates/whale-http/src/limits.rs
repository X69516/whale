use std::time::Duration;

use crate::error::HttpError;

/// Strict size and timing limits enforced on incoming HTTP requests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpLimits {
    pub max_request_line_bytes: usize,
    pub max_header_bytes: usize,
    pub max_header_count: usize,
    pub max_body_bytes: usize,
    pub request_timeout: Duration,
}

impl Default for HttpLimits {
    fn default() -> Self {
        Self {
            max_request_line_bytes: 4096,
            max_header_bytes: 16 * 1024,
            max_header_count: 64,
            max_body_bytes: 1024 * 1024,
            request_timeout: Duration::from_secs(15),
        }
    }
}

impl HttpLimits {
    /// Validates that all configured HTTP limits are non-zero.
    pub fn validate(&self) -> Result<(), HttpError> {
        if self.max_request_line_bytes == 0 {
            return Err(HttpError::InvalidConfig(
                "max_request_line_bytes must be greater than zero",
            ));
        }

        if self.max_header_bytes == 0 {
            return Err(HttpError::InvalidConfig(
                "max_header_bytes must be greater than zero",
            ));
        }

        if self.max_header_count == 0 {
            return Err(HttpError::InvalidConfig(
                "max_header_count must be greater than zero",
            ));
        }

        if self.request_timeout.is_zero() {
            return Err(HttpError::InvalidConfig(
                "request_timeout must be greater than zero",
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
        assert!(HttpLimits::default().validate().is_ok());
    }

    #[test]
    fn rejects_zero_request_line_limit() {
        let limits = HttpLimits {
            max_request_line_bytes: 0,
            ..HttpLimits::default()
        };

        assert!(matches!(
            limits.validate(),
            Err(HttpError::InvalidConfig(_))
        ));
    }

    #[test]
    fn rejects_zero_header_limit() {
        let limits = HttpLimits {
            max_header_bytes: 0,
            ..HttpLimits::default()
        };

        assert!(matches!(
            limits.validate(),
            Err(HttpError::InvalidConfig(_))
        ));
    }

    #[test]
    fn rejects_zero_header_count() {
        let limits = HttpLimits {
            max_header_count: 0,
            ..HttpLimits::default()
        };

        assert!(matches!(
            limits.validate(),
            Err(HttpError::InvalidConfig(_))
        ));
    }

    #[test]
    fn rejects_zero_request_timeout() {
        let limits = HttpLimits {
            request_timeout: Duration::ZERO,
            ..HttpLimits::default()
        };

        assert!(matches!(
            limits.validate(),
            Err(HttpError::InvalidConfig(_))
        ));
    }
}
