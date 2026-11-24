use std::{io, path::PathBuf};

/// Errors produced while validating or applying OS sandbox restrictions.
#[derive(Debug, thiserror::Error)]
pub enum SandboxError {
    #[error("invalid sandbox profile: {0}")]
    InvalidProfile(&'static str),

    #[error("filesystem access denied for path: {}", .0.display())]
    PathNotAllowed(PathBuf),

    #[error("path traversal component '..' is forbidden: {}", .0.display())]
    PathTraversal(PathBuf),

    #[error("sandbox operation '{operation}' failed: {source}")]
    SyscallFailed {
        operation: &'static str,
        #[source]
        source: io::Error,
    },

    #[error("sandbox operation unsupported on this platform: {0}")]
    UnsupportedPlatform(&'static str),
}
