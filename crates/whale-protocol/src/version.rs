

use crate::error::ProtocolError;

/// Current protocol major version.
pub const PROTOCOL_VERSION_MAJOR: u16 = 1;

/// Current protocol minor version.
pub const PROTOCOL_VERSION_MINOR: u16 = 0;

/// Current protocol patch version.
pub const PROTOCOL_VERSION_PATCH: u16 = 0;

pub const fn protocol_version() -> (u16, u16, u16) {
    (
        PROTOCOL_VERSION_MAJOR,
        PROTOCOL_VERSION_MINOR,
        PROTOCOL_VERSION_PATCH,
    )
}

/// Checks whether the remote protocol version is supported.
///
/// For v1, only the same major version is accepted.
pub fn validate_protocol_version(
    remote: (u16, u16, u16),
) -> Result<(), ProtocolError> {
    if remote.0 != PROTOCOL_VERSION_MAJOR {
        return Err(ProtocolError::UnsupportedVersion {
            major: remote.0,
            minor: remote.1,
            patch: remote.2,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_current_version() {
        assert!(validate_protocol_version(protocol_version()).is_ok());
    }

    #[test]
    fn accepts_compatible_minor_version() {
        assert!(validate_protocol_version((1, 5, 0)).is_ok());
    }

    #[test]
    fn rejects_different_major_version() {
        assert!(validate_protocol_version((2, 0, 0)).is_err());
    }
}

