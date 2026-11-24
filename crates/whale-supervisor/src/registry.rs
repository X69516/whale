use std::collections::BTreeMap;

use whale_worker::{ResourceUsage, WorkerHandle, WorkerId, WorkerSpec};

use crate::error::SupervisorError;

/// Deterministic registry of supervised workers bounded by `max_workers`.
#[derive(Debug, Clone)]
pub struct WorkerRegistry {
    workers: BTreeMap<WorkerId, WorkerHandle>,
    max_workers: usize,
}

impl WorkerRegistry {
    /// Creates an empty registry enforcing `max_workers`.
    pub fn new(max_workers: usize) -> Self {
        Self {
            workers: BTreeMap::new(),
            max_workers,
        }
    }

    /// Registers a new worker specification, enforcing uniqueness and capacity.
    pub fn register(&mut self, spec: WorkerSpec) -> Result<(), SupervisorError> {
        let id = spec.id;

        if self.workers.contains_key(&id) {
            return Err(SupervisorError::AlreadyRegistered(id));
        }

        if self.workers.len() >= self.max_workers {
            return Err(SupervisorError::CapacityReached {
                max_workers: self.max_workers,
            });
        }

        self.workers.insert(id, WorkerHandle::new(spec));
        Ok(())
    }

    pub fn get(&self, id: WorkerId) -> Option<&WorkerHandle> {
        self.workers.get(&id)
    }

    pub fn get_mut(&mut self, id: WorkerId) -> Option<&mut WorkerHandle> {
        self.workers.get_mut(&id)
    }

    /// Removes a worker from the registry once it has reached a terminal state.
    pub fn unregister(&mut self, id: WorkerId) -> Result<WorkerHandle, SupervisorError> {
        let handle = self
            .workers
            .get(&id)
            .ok_or(SupervisorError::WorkerNotFound(id))?;

        if !handle.state().is_terminal() {
            return Err(SupervisorError::WorkerStillActive(id));
        }

        self.workers
            .remove(&id)
            .ok_or(SupervisorError::WorkerNotFound(id))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&WorkerId, &WorkerHandle)> {
        self.workers.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&WorkerId, &mut WorkerHandle)> {
        self.workers.iter_mut()
    }

    /// Sums resource usage across all registered workers.
    pub fn total_usage(&self) -> ResourceUsage {
        let mut total = ResourceUsage::default();
        for handle in self.workers.values() {
            total.accumulate(handle.usage());
        }
        total
    }

    pub fn len(&self) -> usize {
        self.workers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.workers.is_empty()
    }
}
