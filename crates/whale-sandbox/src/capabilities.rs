use crate::error::SandboxError;

/// Linux capabilities recognized by Whale's least-privilege model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinuxCapability {
    NetBindService,
    SysChroot,
    SetUid,
    SetGid,
    Kill,
}

/// Capability and privilege-escalation policy applied to sandboxed processes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapabilityPolicy {
    pub no_new_privs: bool,
    pub disable_dumpable: bool,
    pub retained: Vec<LinuxCapability>,
}

impl Default for CapabilityPolicy {
    fn default() -> Self {
        Self::drop_all()
    }
}

impl CapabilityPolicy {
    /// Creates a strict least-privilege policy dropping all capabilities,
    /// enabling `PR_SET_NO_NEW_PRIVS`, and disabling `PR_SET_DUMPABLE`.
    pub fn drop_all() -> Self {
        Self {
            no_new_privs: true,
            disable_dumpable: true,
            retained: Vec::new(),
        }
    }

    /// Validates that dangerous privilege-granting capabilities are not retained
    /// when `no_new_privs` is enabled without explicit justification.
    pub fn validate(&self) -> Result<(), SandboxError> {
        if !self.no_new_privs && !self.retained.is_empty() {
            return Err(SandboxError::InvalidProfile(
                "retaining capabilities requires no_new_privs to remain enabled",
            ));
        }

        Ok(())
    }

    /// Applies privilege-escalation restrictions (`no_new_privs`, `dumpable`) on Linux.
    #[cfg(target_os = "linux")]
    pub fn apply(&self) -> Result<(), SandboxError> {
        use nix::sys::prctl;

        self.validate()?;

        if self.no_new_privs {
            prctl::set_no_new_privs().map_err(|err| SandboxError::SyscallFailed {
                operation: "prctl(PR_SET_NO_NEW_PRIVS)",
                source: err.into(),
            })?;
        }

        if self.disable_dumpable {
            prctl::set_dumpable(false).map_err(|err| SandboxError::SyscallFailed {
                operation: "prctl(PR_SET_DUMPABLE, 0)",
                source: err.into(),
            })?;
        }

        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    pub fn apply(&self) -> Result<(), SandboxError> {
        self.validate()?;
        Ok(())
    }
}
