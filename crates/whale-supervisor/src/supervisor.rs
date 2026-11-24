use whale_config::SupervisorConfig;
use whale_worker::{ResourceUsage, WorkerHandle, WorkerId, WorkerSpec};

use crate::{error::SupervisorError, registry::WorkerRegistry};

/// Coordinates worker lifecycle transitions, restarts, and resource accounting.
#[derive(Debug, Clone)]
pub struct WorkerSupervisor {
    config: SupervisorConfig,
    registry: WorkerRegistry,
}

impl WorkerSupervisor {
    /// Creates a new supervisor from a validated [`SupervisorConfig`].
    pub fn new(config: SupervisorConfig) -> Result<Self, SupervisorError> {
        config.validate()?;
        let max_workers = config.max_workers;

        Ok(Self {
            config,
            registry: WorkerRegistry::new(max_workers),
        })
    }

    pub fn config(&self) -> &SupervisorConfig {
        &self.config
    }

    pub fn register(&mut self, spec: WorkerSpec) -> Result<(), SupervisorError> {
        self.registry.register(spec)
    }

    pub fn get(&self, id: WorkerId) -> Option<&WorkerHandle> {
        self.registry.get(id)
    }

    pub fn len(&self) -> usize {
        self.registry.len()
    }

    pub fn is_empty(&self) -> bool {
        self.registry.is_empty()
    }

    pub fn mark_ready(&mut self, id: WorkerId) -> Result<(), SupervisorError> {
        let handle = self
            .registry
            .get_mut(id)
            .ok_or(SupervisorError::WorkerNotFound(id))?;
        handle.mark_ready()?;
        Ok(())
    }

    pub fn start(&mut self, id: WorkerId) -> Result<(), SupervisorError> {
        let handle = self
            .registry
            .get_mut(id)
            .ok_or(SupervisorError::WorkerNotFound(id))?;
        handle.start()?;
        Ok(())
    }

    /// Gracefully stops a worker through `ShuttingDown` -> `Stopped`.
    pub fn stop(&mut self, id: WorkerId) -> Result<(), SupervisorError> {
        let handle = self
            .registry
            .get_mut(id)
            .ok_or(SupervisorError::WorkerNotFound(id))?;
        handle.begin_shutdown()?;
        handle.mark_stopped()?;
        Ok(())
    }

    pub fn fail(&mut self, id: WorkerId) -> Result<(), SupervisorError> {
        let handle = self
            .registry
            .get_mut(id)
            .ok_or(SupervisorError::WorkerNotFound(id))?;
        handle.mark_failed()?;
        Ok(())
    }

    /// Restarts a failed or stopped worker within `config.restart_limit`.
    pub fn restart(&mut self, id: WorkerId) -> Result<u32, SupervisorError> {
        let restart_limit = self.config.restart_limit;
        let handle = self
            .registry
            .get_mut(id)
            .ok_or(SupervisorError::WorkerNotFound(id))?;
        let count = handle.prepare_restart(restart_limit)?;
        Ok(count)
    }

    /// Records resource usage for a worker, marking it failed if its budget is exceeded.
    pub fn report_usage(
        &mut self,
        id: WorkerId,
        usage: ResourceUsage,
    ) -> Result<(), SupervisorError> {
        let handle = self
            .registry
            .get_mut(id)
            .ok_or(SupervisorError::WorkerNotFound(id))?;

        if let Err(err) = handle.record_usage(usage) {
            if !handle.state().is_terminal() {
                let _ = handle.mark_failed();
            }
            return Err(err.into());
        }

        Ok(())
    }

    /// Returns aggregate resource usage across all registered workers.
    pub fn total_usage(&self) -> ResourceUsage {
        self.registry.total_usage()
    }

    /// Gracefully stops all non-terminal workers, returning how many were stopped.
    pub fn shutdown_all(&mut self) -> Result<usize, SupervisorError> {
        let mut stopped = 0;

        for (_, handle) in self.registry.iter_mut() {
            if !handle.state().is_terminal() {
                handle.begin_shutdown()?;
                handle.mark_stopped()?;
                stopped += 1;
            }
        }

        Ok(stopped)
    }

    pub fn unregister(&mut self, id: WorkerId) -> Result<WorkerHandle, SupervisorError> {
        self.registry.unregister(id)
    }
}
