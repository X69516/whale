
/// Current protocol major version.
pub const PROTOCOL_VERSION_MAJOR: u16 = 1;

/// Current protocol minor version.
pub const PROTOCOL_VERSION_MINOR: u16 = 0;

/// Current protocol patch version.
pub const PROTOCOL_VERSION_PATCH: u16 = 0;

/// Returns the current protocol version.
pub const fn protocol_version() -> (u16, u16, u16) {
    (
        PROTOCOL_VERSION_MAJOR,
        PROTOCOL_VERSION_MINOR,
        PROTOCOL_VERSION_PATCH,
    )
}

