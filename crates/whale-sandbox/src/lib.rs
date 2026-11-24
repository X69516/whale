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
pub use sandbox::{IsolationReport, ProcessIsolationStatus, SandboxProfile, verify_isolation};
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

        #[cfg(target_os = "linux")]
        {
            let bpf = profile.compile_bpf().unwrap().unwrap();
            assert!(!bpf.is_empty());

            let bad = SeccompProfile::Allowlist {
                default_action: SeccompAction::KillProcess,
                allowed_syscalls: vec!["unknown_syscall".to_string()],
            };
            assert!(bad.compile_bpf().is_err());
        }
    }

    #[test]
    fn parses_proc_status_isolation_fields() {
        let sample = "Name:\tworker\nNoNewPrivs:\t1\nSeccomp:\t2\nCapEff:\t0000000000000000\n";
        let status = ProcessIsolationStatus::parse_proc_status(sample).unwrap();

        assert!(status.no_new_privs);
        assert_eq!(status.seccomp_mode, 2);
        assert_eq!(status.cap_eff, "0000000000000000");

        let profile = SandboxProfile::default();
        let report = verify_isolation(&profile, &status);
        assert!(report.compliant);
        assert!(report.violations.is_empty());

        let unisolated = ProcessIsolationStatus::parse_proc_status(
            "NoNewPrivs:\t0\nSeccomp:\t0\nCapEff:\t0000000000000001\n",
        )
        .unwrap();
        let failed = verify_isolation(&profile, &unisolated);
        assert!(!failed.compliant);
        assert_eq!(failed.violations.len(), 3);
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
