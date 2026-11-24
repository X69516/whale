#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod error;
pub mod registry;
pub mod supervisor;

pub use error::SupervisorError;
pub use registry::WorkerRegistry;
pub use supervisor::WorkerSupervisor;

#[cfg(test)]
mod tests {
    use whale_config::SupervisorConfig;
    use whale_core::LifecycleState;
    use whale_worker::{
        ResourceBudget, ResourceUsage, WorkerError, WorkerId, WorkerRole, WorkerSpec,
    };

    use super::*;

    fn worker_spec(id: u64, name: &str) -> WorkerSpec {
        WorkerSpec::new(
            WorkerId::try_from(id).unwrap(),
            name,
            WorkerRole::Http,
            ResourceBudget::default(),
        )
        .unwrap()
    }

    #[test]
    fn enforces_max_workers_capacity() {
        let config = SupervisorConfig {
            max_workers: 1,
            ..SupervisorConfig::default()
        };
        let mut supervisor = WorkerSupervisor::new(config).unwrap();

        supervisor.register(worker_spec(1, "worker-1")).unwrap();
        let err = supervisor.register(worker_spec(2, "worker-2")).unwrap_err();

        assert!(matches!(
            err,
            SupervisorError::CapacityReached { max_workers: 1 }
        ));
    }

    #[test]
    fn tracks_lifecycle_and_resource_accounting() {
        let mut supervisor = WorkerSupervisor::new(SupervisorConfig::default()).unwrap();
        let id1 = WorkerId::try_from(1).unwrap();
        let id2 = WorkerId::try_from(2).unwrap();

        supervisor.register(worker_spec(1, "worker-1")).unwrap();
        supervisor.register(worker_spec(2, "worker-2")).unwrap();

        supervisor.mark_ready(id1).unwrap();
        supervisor.start(id1).unwrap();
        assert_eq!(
            supervisor.get(id1).unwrap().state(),
            LifecycleState::Running
        );

        supervisor
            .report_usage(
                id1,
                ResourceUsage {
                    memory_bytes: 2048,
                    open_fds: 10,
                    cpu_time_ms: 100,
                    inflight_requests: 3,
                    requests_handled: 50,
                },
            )
            .unwrap();
        supervisor
            .report_usage(
                id2,
                ResourceUsage {
                    memory_bytes: 1024,
                    open_fds: 5,
                    cpu_time_ms: 40,
                    inflight_requests: 1,
                    requests_handled: 20,
                },
            )
            .unwrap();

        let total = supervisor.total_usage();
        assert_eq!(total.memory_bytes, 3072);
        assert_eq!(total.open_fds, 15);
        assert_eq!(total.requests_handled, 70);

        let stopped = supervisor.shutdown_all().unwrap();
        assert_eq!(stopped, 2);
        assert_eq!(
            supervisor.get(id1).unwrap().state(),
            LifecycleState::Stopped
        );
        assert!(supervisor.unregister(id1).is_ok());
    }

    #[test]
    fn marks_worker_failed_on_budget_exceeded_and_allows_restart() {
        let config = SupervisorConfig {
            restart_limit: 1,
            ..SupervisorConfig::default()
        };
        let mut supervisor = WorkerSupervisor::new(config).unwrap();
        let id = WorkerId::try_from(1).unwrap();

        supervisor.register(worker_spec(1, "worker-1")).unwrap();
        supervisor.mark_ready(id).unwrap();
        supervisor.start(id).unwrap();

        let over = ResourceUsage {
            memory_bytes: ResourceBudget::default().max_memory_bytes + 1,
            ..ResourceUsage::default()
        };
        let err = supervisor.report_usage(id, over).unwrap_err();
        assert!(matches!(
            err,
            SupervisorError::Worker(WorkerError::BudgetExceeded { .. })
        ));
        assert_eq!(supervisor.get(id).unwrap().state(), LifecycleState::Failed);

        assert_eq!(supervisor.restart(id).unwrap(), 1);
        assert_eq!(
            supervisor.get(id).unwrap().state(),
            LifecycleState::Initializing
        );

        supervisor.fail(id).unwrap();
        assert!(matches!(
            supervisor.restart(id),
            Err(SupervisorError::Worker(
                WorkerError::RestartLimitExceeded { .. }
            ))
        ));
    }

    #[test]
    fn rejects_unregistering_active_worker() {
        let mut supervisor = WorkerSupervisor::new(SupervisorConfig::default()).unwrap();
        let id = WorkerId::try_from(1).unwrap();

        supervisor.register(worker_spec(1, "worker-1")).unwrap();
        assert!(matches!(
            supervisor.unregister(id),
            Err(SupervisorError::WorkerStillActive(_))
        ));
    }
}
