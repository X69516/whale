use std::path::{Component, Path, PathBuf};

use crate::error::SandboxError;

/// Default-deny filesystem restriction policy for sandboxed workers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilesystemPolicy {
    pub allowed_read_roots: Vec<PathBuf>,
    pub allowed_write_roots: Vec<PathBuf>,
}

impl FilesystemPolicy {
    /// Creates a policy with no permitted read or write paths (complete deny).
    pub fn deny_all() -> Self {
        Self::default()
    }

    /// Validates that configured root paths are absolute and free of traversal segments.
    pub fn validate(&self) -> Result<(), SandboxError> {
        for root in self
            .allowed_read_roots
            .iter()
            .chain(self.allowed_write_roots.iter())
        {
            if !root.is_absolute() {
                return Err(SandboxError::InvalidProfile(
                    "filesystem sandbox roots must be absolute paths",
                ));
            }

            if contains_parent_traversal(root) {
                return Err(SandboxError::PathTraversal(root.clone()));
            }
        }

        Ok(())
    }

    /// Verifies whether reading `path` is allowed under this policy.
    pub fn check_read(&self, path: &Path) -> Result<PathBuf, SandboxError> {
        check_within_roots(path, &self.allowed_read_roots)
    }

    /// Verifies whether writing `path` is allowed under this policy.
    pub fn check_write(&self, path: &Path) -> Result<PathBuf, SandboxError> {
        check_within_roots(path, &self.allowed_write_roots)
    }
}

fn contains_parent_traversal(path: &Path) -> bool {
    path.components()
        .any(|component| matches!(component, Component::ParentDir))
}

fn check_within_roots(path: &Path, roots: &[PathBuf]) -> Result<PathBuf, SandboxError> {
    if contains_parent_traversal(path) {
        return Err(SandboxError::PathTraversal(path.to_path_buf()));
    }

    if !path.is_absolute() {
        return Err(SandboxError::PathNotAllowed(path.to_path_buf()));
    }

    let resolved = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());

    for root in roots {
        let canonical_root = root.canonicalize().unwrap_or_else(|_| root.clone());
        if resolved.starts_with(&canonical_root) {
            return Ok(resolved);
        }
    }

    Err(SandboxError::PathNotAllowed(path.to_path_buf()))
}
