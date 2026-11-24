#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod capabilities;
pub mod error;
pub mod fs;
pub mod limits;
pub mod sandbox;
pub mod seccomp;

pub use capabilities::{CapabilityPolicy, LinuxCapability};
pub use error::SandboxError;
pub use fs::FilesystemPolicy;
pub use limits::OsResourceLimits;
pub use sandbox::{ProcessIsolationStatus, SandboxProfile};
pub use seccomp::{SeccompAction, SeccompProfile};

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn default_sandbox_profile_is_valid() {
        let profile = SandboxProfile::default();
        assert!(profile.validate().is_ok());
    }

    #[test]
    fn filesystem_policy_blocks_traversal_and_unlisted_paths() {
        let policy = FilesystemPolicy {
            allowed_read_roots: vec![PathBuf::from("/tmp")],
            allowed_write_roots: vec![],
        };

        assert!(policy.validate().is_ok());
        assert!(policy.check_read(&PathBuf::from("/tmp/whale-test")).is_ok());
        assert!(matches!(
            policy.check_read(&PathBuf::from("/etc/passwd")),
            Err(SandboxError::PathNotAllowed(_))
        ));
        assert!(matches!(
            policy.check_read(&PathBuf::from("/tmp/../etc/passwd")),
            Err(SandboxError::PathTraversal(_))
        ));
        assert!(matches!(
            policy.check_write(&PathBuf::from("/tmp/out")),
            Err(SandboxError::PathNotAllowed(_))
        ));
    }

    #[test]
    fn seccomp_profile_allows_worker_syscalls_and_blocks_execve() {
        let profile = SeccompProfile::worker_default();
        assert!(profile.validate().is_ok());
        assert!(profile.is_syscall_allowed("read"));
        assert!(profile.is_syscall_allowed("write"));
        assert!(!profile.is_syscall_allowed("execve"));
        assert!(!profile.is_syscall_allowed("ptrace"));
    }

    #[test]
    fn parses_proc_status_isolation_fields() {
        let sample = "Name:\tworker\nNoNewPrivs:\t1\nSeccomp:\t2\nCapEff:\t0000000000000000\n";
        let status = ProcessIsolationStatus::parse_proc_status(sample).unwrap();

        assert!(status.no_new_privs);
        assert_eq!(status.seccomp_mode, 2);
        assert_eq!(status.cap_eff, "0000000000000000");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_current_proc_status_and_applies_safe_core_dump_limit() {
        assert!(ProcessIsolationStatus::read_current().is_ok());

        // Apply only core dump disablement so we do not alter test runner NOFILE/AS/CPU limits.
        let limits = OsResourceLimits {
            max_open_files: None,
            max_memory_bytes: None,
            max_cpu_seconds: None,
            max_file_size_bytes: None,
            disable_core_dumps: true,
        };
        assert!(limits.apply().is_ok());
    }
}
