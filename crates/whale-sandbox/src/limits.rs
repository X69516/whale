use crate::error::SandboxError;

/// OS-level resource limits (`setrlimit`) enforced inside a worker sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsResourceLimits {
    pub max_open_files: Option<u64>,
    pub max_memory_bytes: Option<u64>,
    pub max_cpu_seconds: Option<u64>,
    pub max_file_size_bytes: Option<u64>,
    pub disable_core_dumps: bool,
}

impl Default for OsResourceLimits {
    fn default() -> Self {
        Self {
            max_open_files: Some(256),
            max_memory_bytes: Some(512 * 1024 * 1024),
            max_cpu_seconds: Some(60),
            max_file_size_bytes: Some(16 * 1024 * 1024),
            disable_core_dumps: true,
        }
    }
}

impl OsResourceLimits {
    /// Validates that any specified resource bounds are strictly positive.
    pub fn validate(&self) -> Result<(), SandboxError> {
        if self.max_open_files == Some(0) {
            return Err(SandboxError::InvalidProfile(
                "max_open_files cannot be zero",
            ));
        }

        if self.max_memory_bytes == Some(0) {
            return Err(SandboxError::InvalidProfile(
                "max_memory_bytes cannot be zero",
            ));
        }

        if self.max_cpu_seconds == Some(0) {
            return Err(SandboxError::InvalidProfile(
                "max_cpu_seconds cannot be zero",
            ));
        }

        if self.max_file_size_bytes == Some(0) {
            return Err(SandboxError::InvalidProfile(
                "max_file_size_bytes cannot be zero",
            ));
        }

        Ok(())
    }

    /// Applies configured `RLIMIT_*` bounds to the current process on Unix.
    #[cfg(unix)]
    pub fn apply(&self) -> Result<(), SandboxError> {
        use nix::sys::resource::{Resource, getrlimit, setrlimit};

        self.validate()?;

        if self.disable_core_dumps {
            setrlimit(Resource::RLIMIT_CORE, 0, 0).map_err(|err| SandboxError::SyscallFailed {
                operation: "setrlimit(RLIMIT_CORE)",
                source: err.into(),
            })?;
        }

        if let Some(limit) = self.max_open_files {
            let (_, hard) =
                getrlimit(Resource::RLIMIT_NOFILE).map_err(|err| SandboxError::SyscallFailed {
                    operation: "getrlimit(RLIMIT_NOFILE)",
                    source: err.into(),
                })?;
            let clamped = limit.min(hard);
            setrlimit(Resource::RLIMIT_NOFILE, clamped, clamped).map_err(|err| {
                SandboxError::SyscallFailed {
                    operation: "setrlimit(RLIMIT_NOFILE)",
                    source: err.into(),
                }
            })?;
        }

        if let Some(limit) = self.max_memory_bytes {
            let (_, hard) =
                getrlimit(Resource::RLIMIT_AS).map_err(|err| SandboxError::SyscallFailed {
                    operation: "getrlimit(RLIMIT_AS)",
                    source: err.into(),
                })?;
            let clamped = limit.min(hard);
            setrlimit(Resource::RLIMIT_AS, clamped, clamped).map_err(|err| {
                SandboxError::SyscallFailed {
                    operation: "setrlimit(RLIMIT_AS)",
                    source: err.into(),
                }
            })?;
        }

        if let Some(limit) = self.max_cpu_seconds {
            let (_, hard) =
                getrlimit(Resource::RLIMIT_CPU).map_err(|err| SandboxError::SyscallFailed {
                    operation: "getrlimit(RLIMIT_CPU)",
                    source: err.into(),
                })?;
            let clamped = limit.min(hard);
            setrlimit(Resource::RLIMIT_CPU, clamped, clamped).map_err(|err| {
                SandboxError::SyscallFailed {
                    operation: "setrlimit(RLIMIT_CPU)",
                    source: err.into(),
                }
            })?;
        }

        if let Some(limit) = self.max_file_size_bytes {
            let (_, hard) =
                getrlimit(Resource::RLIMIT_FSIZE).map_err(|err| SandboxError::SyscallFailed {
                    operation: "getrlimit(RLIMIT_FSIZE)",
                    source: err.into(),
                })?;
            let clamped = limit.min(hard);
            setrlimit(Resource::RLIMIT_FSIZE, clamped, clamped).map_err(|err| {
                SandboxError::SyscallFailed {
                    operation: "setrlimit(RLIMIT_FSIZE)",
                    source: err.into(),
                }
            })?;
        }

        Ok(())
    }

    #[cfg(not(unix))]
    pub fn apply(&self) -> Result<(), SandboxError> {
        Err(SandboxError::UnsupportedPlatform(
            "POSIX resource limits require Unix",
        ))
    }
}
