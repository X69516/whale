use crate::error::SandboxError;

/// Action taken when a seccomp filter blocks a disallowed system call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeccompAction {
    KillProcess,
    Errno(u16),
}

/// System call allowlist profile for worker isolation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeccompProfile {
    Disabled,
    Allowlist {
        default_action: SeccompAction,
        allowed_syscalls: Vec<String>,
    },
}

impl Default for SeccompProfile {
    fn default() -> Self {
        Self::worker_default()
    }
}

impl SeccompProfile {
    /// Returns the baseline allowlist of syscalls needed by an isolated HTTP/IPC worker.
    pub fn worker_default() -> Self {
        Self::Allowlist {
            default_action: SeccompAction::Errno(1), // EPERM
            allowed_syscalls: [
                "read",
                "write",
                "close",
                "fstat",
                "epoll_wait",
                "epoll_ctl",
                "accept4",
                "recvfrom",
                "sendto",
                "futex",
                "brk",
                "mmap",
                "munmap",
                "mprotect",
                "rt_sigreturn",
                "exit",
                "exit_group",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
        }
    }

    /// Validates that any allowlist profile contains at least one non-empty syscall name.
    pub fn validate(&self) -> Result<(), SandboxError> {
        if let Self::Allowlist {
            allowed_syscalls, ..
        } = self
        {
            if allowed_syscalls.is_empty() {
                return Err(SandboxError::InvalidProfile(
                    "seccomp allowlist cannot be empty",
                ));
            }

            if allowed_syscalls.iter().any(|name| name.trim().is_empty()) {
                return Err(SandboxError::InvalidProfile(
                    "seccomp syscall name cannot be empty",
                ));
            }
        }

        Ok(())
    }

    /// Checks whether `syscall` is permitted under this profile.
    pub fn is_syscall_allowed(&self, syscall: &str) -> bool {
        match self {
            Self::Disabled => true,
            Self::Allowlist {
                allowed_syscalls, ..
            } => allowed_syscalls.iter().any(|allowed| allowed == syscall),
        }
    }
}
