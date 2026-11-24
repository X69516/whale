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
                "epoll_pwait",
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

    /// Compiles this profile into a Linux seccomp-BPF program.
    #[cfg(target_os = "linux")]
    pub fn compile_bpf(&self) -> Result<Option<seccompiler::BpfProgram>, SandboxError> {
        use std::collections::BTreeMap;

        use seccompiler::{SeccompAction as BpfAction, SeccompFilter, TargetArch};

        self.validate()?;

        let Self::Allowlist {
            default_action,
            allowed_syscalls,
        } = self
        else {
            return Ok(None);
        };

        let mut rules: BTreeMap<i64, Vec<seccompiler::SeccompRule>> = BTreeMap::new();
        for name in allowed_syscalls {
            let number = syscall_number(name)?;
            rules.entry(number).or_default();
        }

        let mismatch_action = match default_action {
            SeccompAction::KillProcess => BpfAction::KillProcess,
            SeccompAction::Errno(code) => BpfAction::Errno(u32::from(*code)),
        };

        let arch: TargetArch = std::env::consts::ARCH.try_into().map_err(|_| {
            SandboxError::UnsupportedPlatform("unsupported CPU architecture for seccomp")
        })?;

        let filter = SeccompFilter::new(rules, mismatch_action, BpfAction::Allow, arch)
            .map_err(|_| SandboxError::InvalidProfile("failed to construct seccomp filter"))?;

        let bpf: seccompiler::BpfProgram = filter
            .try_into()
            .map_err(|_| SandboxError::InvalidProfile("failed to compile seccomp BPF program"))?;

        Ok(Some(bpf))
    }

    /// Installs the compiled seccomp-BPF filter into the Linux kernel for the current thread.
    #[cfg(target_os = "linux")]
    pub fn apply(&self) -> Result<(), SandboxError> {
        let Some(program) = self.compile_bpf()? else {
            return Ok(());
        };

        seccompiler::apply_filter(&program).map_err(|err| SandboxError::SyscallFailed {
            operation: "seccomp(SECCOMP_SET_MODE_FILTER)",
            source: std::io::Error::other(err.to_string()),
        })
    }

    #[cfg(not(target_os = "linux"))]
    pub fn apply(&self) -> Result<(), SandboxError> {
        self.validate()?;
        Ok(())
    }
}

#[cfg(target_os = "linux")]
fn syscall_number(name: &str) -> Result<i64, SandboxError> {
    match name {
        "read" => Ok(libc::SYS_read),
        "write" => Ok(libc::SYS_write),
        "close" => Ok(libc::SYS_close),
        "fstat" => Ok(libc::SYS_fstat),
        "epoll_pwait" => Ok(libc::SYS_epoll_pwait),
        "epoll_ctl" => Ok(libc::SYS_epoll_ctl),
        "accept4" => Ok(libc::SYS_accept4),
        "recvfrom" => Ok(libc::SYS_recvfrom),
        "sendto" => Ok(libc::SYS_sendto),
        "futex" => Ok(libc::SYS_futex),
        "brk" => Ok(libc::SYS_brk),
        "mmap" => Ok(libc::SYS_mmap),
        "munmap" => Ok(libc::SYS_munmap),
        "mprotect" => Ok(libc::SYS_mprotect),
        "rt_sigreturn" => Ok(libc::SYS_rt_sigreturn),
        "exit" => Ok(libc::SYS_exit),
        "exit_group" => Ok(libc::SYS_exit_group),
        _ => Err(SandboxError::InvalidProfile(
            "unsupported syscall name in seccomp allowlist",
        )),
    }
}
