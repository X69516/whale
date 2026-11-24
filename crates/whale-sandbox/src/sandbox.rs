use crate::{
    capabilities::CapabilityPolicy, error::SandboxError, fs::FilesystemPolicy,
    limits::OsResourceLimits, seccomp::SeccompProfile,
};

/// Complete OS isolation profile applied to a Whale worker.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SandboxProfile {
    pub resources: OsResourceLimits,
    pub filesystem: FilesystemPolicy,
    pub capabilities: CapabilityPolicy,
    pub seccomp: SeccompProfile,
}

impl SandboxProfile {
    /// Validates all sub-policies of the sandbox profile.
    pub fn validate(&self) -> Result<(), SandboxError> {
        self.resources.validate()?;
        self.filesystem.validate()?;
        self.capabilities.validate()?;
        self.seccomp.validate()?;
        Ok(())
    }

    /// Applies privilege-escalation and OS resource limit restrictions to the current process.
    pub fn apply_process_restrictions(&self) -> Result<(), SandboxError> {
        self.validate()?;
        self.capabilities.apply()?;
        self.resources.apply()?;
        Ok(())
    }
}

/// Snapshot of kernel isolation attributes parsed from `/proc/self/status` on Linux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessIsolationStatus {
    pub no_new_privs: bool,
    pub seccomp_mode: u8,
    pub cap_eff: String,
}

impl ProcessIsolationStatus {
    /// Reads and parses `/proc/self/status` on Linux to verify active isolation flags.
    #[cfg(target_os = "linux")]
    pub fn read_current() -> Result<Self, SandboxError> {
        let content = std::fs::read_to_string("/proc/self/status").map_err(|source| {
            SandboxError::SyscallFailed {
                operation: "read(/proc/self/status)",
                source,
            }
        })?;

        Self::parse_proc_status(&content)
    }

    /// Parses `NoNewPrivs`, `Seccomp`, and `CapEff` fields from `/proc/self/status` text.
    pub fn parse_proc_status(status: &str) -> Result<Self, SandboxError> {
        let mut no_new_privs = None;
        let mut seccomp_mode = None;
        let mut cap_eff = None;

        for line in status.lines() {
            if let Some(value) = line.strip_prefix("NoNewPrivs:") {
                no_new_privs = Some(value.trim() == "1");
            } else if let Some(value) = line.strip_prefix("Seccomp:") {
                seccomp_mode = value.trim().parse::<u8>().ok();
            } else if let Some(value) = line.strip_prefix("CapEff:") {
                cap_eff = Some(value.trim().to_string());
            }
        }

        Ok(Self {
            no_new_privs: no_new_privs.unwrap_or(false),
            seccomp_mode: seccomp_mode.unwrap_or(0),
            cap_eff: cap_eff.unwrap_or_default(),
        })
    }
}
