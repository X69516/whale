use whale_core::{ComponentLifecycle, LifecycleState};

use crate::{
    error::WorkerError,
    id::WorkerId,
    resources::{ResourceBudget, ResourceUsage},
};

/// Functional role assigned to a worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WorkerRole {
    Http,
    Ipc,
    Control,
}

/// Validated specification used to register and launch a worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerSpec {
    pub id: WorkerId,
    pub name: String,
    pub role: WorkerRole,
    pub budget: ResourceBudget,
}

impl WorkerSpec {
    /// Constructs and validates a new [`WorkerSpec`].
    pub fn new(
        id: WorkerId,
        name: impl Into<String>,
        role: WorkerRole,
        budget: ResourceBudget,
    ) -> Result<Self, WorkerError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(WorkerError::EmptyName);
        }

        budget.validate()?;

        Ok(Self {
            id,
            name,
            role,
            budget,
        })
    }
}

/// Runtime state and resource accounting record for a single supervised worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerHandle {
    spec: WorkerSpec,
    lifecycle: ComponentLifecycle,
    usage: ResourceUsage,
    restart_count: u32,
    pid: Option<u32>,
}

impl WorkerHandle {
    /// Creates a new handle in [`LifecycleState::Initializing`].
    pub fn new(spec: WorkerSpec) -> Self {
        Self {
            spec,
            lifecycle: ComponentLifecycle::new(),
            usage: ResourceUsage::default(),
            restart_count: 0,
            pid: None,
        }
    }

    pub fn spec(&self) -> &WorkerSpec {
        &self.spec
    }

    pub const fn id(&self) -> WorkerId {
        self.spec.id
    }

    pub fn name(&self) -> &str {
        &self.spec.name
    }

    pub const fn state(&self) -> LifecycleState {
        self.lifecycle.state()
    }

    pub const fn usage(&self) -> &ResourceUsage {
        &self.usage
    }

    pub const fn restart_count(&self) -> u32 {
        self.restart_count
    }

    pub const fn pid(&self) -> Option<u32> {
        self.pid
    }

    pub fn set_pid(&mut self, pid: Option<u32>) {
        self.pid = pid;
    }

    pub fn mark_ready(&mut self) -> Result<(), WorkerError> {
        self.lifecycle.transition("worker", LifecycleState::Ready)?;
        Ok(())
    }

    pub fn start(&mut self) -> Result<(), WorkerError> {
        self.lifecycle
            .transition("worker", LifecycleState::Running)?;
        Ok(())
    }

    pub fn begin_shutdown(&mut self) -> Result<(), WorkerError> {
        self.lifecycle
            .transition("worker", LifecycleState::ShuttingDown)?;
        Ok(())
    }

    pub fn mark_stopped(&mut self) -> Result<(), WorkerError> {
        self.lifecycle
            .transition("worker", LifecycleState::Stopped)?;
        self.pid = None;
        Ok(())
    }

    pub fn mark_failed(&mut self) -> Result<(), WorkerError> {
        self.lifecycle
            .transition("worker", LifecycleState::Failed)?;
        self.pid = None;
        Ok(())
    }

    /// Updates observed resource usage and fails if the worker exceeds its budget.
    pub fn record_usage(&mut self, usage: ResourceUsage) -> Result<(), WorkerError> {
        self.usage = usage;
        usage.check_budget(&self.spec.budget)
    }

    /// Resets the worker lifecycle for a restart if `restart_limit` has not been reached.
    pub fn prepare_restart(&mut self, restart_limit: u32) -> Result<u32, WorkerError> {
        if self.restart_count >= restart_limit {
            return Err(WorkerError::RestartLimitExceeded {
                worker: self.spec.name.clone(),
                limit: restart_limit,
            });
        }

        self.restart_count += 1;
        self.lifecycle = ComponentLifecycle::new();
        self.usage = ResourceUsage::default();
        self.pid = None;
        Ok(self.restart_count)
    }
}
