use std::time::Duration;

use crate::error::ConfigError;

/// Validates that a string contains a non-whitespace value.
pub fn validate_non_empty(field: &'static str, value: &str) -> Result<(), ConfigError> {
    if value.trim().is_empty() {
        return Err(ConfigError::InvalidValue {
            field,
            reason: "value cannot be empty",
        });
    }

    Ok(())
}

/// Validates that a numeric value is inside an inclusive range.
pub fn validate_range(
    field: &'static str,
    value: u64,
    min: u64,
    max: u64,
) -> Result<(), ConfigError> {
    if min > max {
        return Err(ConfigError::InvalidValue {
            field,
            reason: "minimum cannot exceed maximum",
        });
    }

    if value < min || value > max {
        return Err(ConfigError::OutOfRange { field, min, max });
    }

    Ok(())
}

/// Validates that a duration is inside an inclusive range.
///
/// Uses nanosecond precision to avoid truncating fractional seconds.
pub fn validate_duration(
    field: &'static str,
    value: Duration,
    min: Duration,
    max: Duration,
) -> Result<(), ConfigError> {
    if min > max {
        return Err(ConfigError::InvalidValue {
            field,
            reason: "minimum cannot exceed maximum",
        });
    }

    if value < min || value > max {
        return Err(ConfigError::InvalidValue {
            field,
            reason: "duration is outside the allowed range",
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_non_empty_values() {
        assert!(validate_non_empty("name", "whale").is_ok());
    }

    #[test]
    fn rejects_empty_values() {
        assert!(validate_non_empty("name", " ").is_err());
    }

    #[test]
    fn accepts_values_inside_range() {
        assert!(validate_range("workers", 10, 1, 100).is_ok());
    }

    #[test]
    fn rejects_values_outside_range() {
        assert!(validate_range("workers", 0, 1, 100).is_err());
    }

    #[test]
    fn rejects_invalid_range() {
        assert!(validate_range("workers", 10, 100, 1).is_err());
    }

    #[test]
    fn accepts_duration_inside_range() {
        assert!(
            validate_duration(
                "timeout",
                Duration::from_millis(1500),
                Duration::from_secs(1),
                Duration::from_secs(2),
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_fractional_duration_below_minimum() {
        assert!(
            validate_duration(
                "timeout",
                Duration::from_millis(500),
                Duration::from_secs(1),
                Duration::from_secs(10),
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_fractional_duration_above_maximum() {
        assert!(
            validate_duration(
                "timeout",
                Duration::from_millis(1500),
                Duration::from_secs(1),
                Duration::from_millis(1499),
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_invalid_duration_range() {
        assert!(
            validate_duration(
                "timeout",
                Duration::from_secs(5),
                Duration::from_secs(10),
                Duration::from_secs(1),
            )
            .is_err()
        );
    }
}
