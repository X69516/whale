#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod error;
pub mod id;
pub mod resources;
pub mod worker;

pub use error::WorkerError;
pub use id::WorkerId;
pub use resources::{ResourceBudget, ResourceUsage};
pub use worker::{WorkerHandle, WorkerRole, WorkerSpec};

#[cfg(test)]
mod tests {
    use whale_core::LifecycleState;

    use super::*;

    fn spec(id: u64, name: &str) -> WorkerSpec {
        WorkerSpec::new(
            WorkerId::try_from(id).unwrap(),
            name,
            WorkerRole::Http,
            ResourceBudget::default(),
        )
        .unwrap()
    }

    #[test]
    fn rejects_empty_worker_name() {
        let err = WorkerSpec::new(
            WorkerId::try_from(1).unwrap(),
            " ",
            WorkerRole::Http,
            ResourceBudget::default(),
        )
        .unwrap_err();

        assert!(matches!(err, WorkerError::EmptyName));
    }

    #[test]
    fn enforces_lifecycle_and_budget() {
        let mut handle = WorkerHandle::new(spec(1, "http-worker-1"));
        assert_eq!(handle.state(), LifecycleState::Initializing);

        handle.mark_ready().unwrap();
        handle.start().unwrap();
        assert_eq!(handle.state(), LifecycleState::Running);

        let ok_usage = ResourceUsage {
            memory_bytes: 1024,
            open_fds: 12,
            cpu_time_ms: 50,
            inflight_requests: 2,
            requests_handled: 10,
        };
        assert!(handle.record_usage(ok_usage).is_ok());

        let over_budget = ResourceUsage {
            memory_bytes: handle.spec().budget.max_memory_bytes + 1,
            ..ok_usage
        };
        assert!(matches!(
            handle.record_usage(over_budget),
            Err(WorkerError::BudgetExceeded {
                resource: "memory_bytes",
                ..
            })
        ));
    }

    #[test]
    fn enforces_restart_limit() {
        let mut handle = WorkerHandle::new(spec(1, "http-worker-1"));
        handle.mark_failed().unwrap();

        assert_eq!(handle.prepare_restart(1).unwrap(), 1);
        assert_eq!(handle.state(), LifecycleState::Initializing);

        handle.mark_failed().unwrap();
        assert!(matches!(
            handle.prepare_restart(1),
            Err(WorkerError::RestartLimitExceeded { limit: 1, .. })
        ));
    }
}
