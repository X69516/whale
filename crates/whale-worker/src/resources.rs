use crate::error::WorkerError;

/// Resource limits enforced on an individual worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceBudget {
    pub max_memory_bytes: u64,
    pub max_open_fds: u64,
    pub max_cpu_time_ms: u64,
    pub max_inflight_requests: usize,
}

impl Default for ResourceBudget {
    fn default() -> Self {
        Self {
            max_memory_bytes: 256 * 1024 * 1024,
            max_open_fds: 256,
            max_cpu_time_ms: 60_000,
            max_inflight_requests: 256,
        }
    }
}

impl ResourceBudget {
    /// Validates that all budget bounds are strictly positive.
    pub fn validate(&self) -> Result<(), WorkerError> {
        if self.max_memory_bytes == 0 {
            return Err(WorkerError::InvalidBudget(
                "max_memory_bytes must be greater than zero",
            ));
        }

        if self.max_open_fds == 0 {
            return Err(WorkerError::InvalidBudget(
                "max_open_fds must be greater than zero",
            ));
        }

        if self.max_cpu_time_ms == 0 {
            return Err(WorkerError::InvalidBudget(
                "max_cpu_time_ms must be greater than zero",
            ));
        }

        if self.max_inflight_requests == 0 {
            return Err(WorkerError::InvalidBudget(
                "max_inflight_requests must be greater than zero",
            ));
        }

        Ok(())
    }
}

/// Snapshot of resources consumed by a worker.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResourceUsage {
    pub memory_bytes: u64,
    pub open_fds: u64,
    pub cpu_time_ms: u64,
    pub inflight_requests: usize,
    pub requests_handled: u64,
}

impl ResourceUsage {
    /// Checks whether this usage snapshot stays within `budget`.
    pub fn check_budget(&self, budget: &ResourceBudget) -> Result<(), WorkerError> {
        if self.memory_bytes > budget.max_memory_bytes {
            return Err(WorkerError::BudgetExceeded {
                resource: "memory_bytes",
                actual: self.memory_bytes,
                limit: budget.max_memory_bytes,
            });
        }

        if self.open_fds > budget.max_open_fds {
            return Err(WorkerError::BudgetExceeded {
                resource: "open_fds",
                actual: self.open_fds,
                limit: budget.max_open_fds,
            });
        }

        if self.cpu_time_ms > budget.max_cpu_time_ms {
            return Err(WorkerError::BudgetExceeded {
                resource: "cpu_time_ms",
                actual: self.cpu_time_ms,
                limit: budget.max_cpu_time_ms,
            });
        }

        if self.inflight_requests > budget.max_inflight_requests {
            return Err(WorkerError::BudgetExceeded {
                resource: "inflight_requests",
                actual: self.inflight_requests as u64,
                limit: budget.max_inflight_requests as u64,
            });
        }

        Ok(())
    }

    /// Accumulates another worker's usage into an aggregate total.
    pub fn accumulate(&mut self, other: &Self) {
        self.memory_bytes = self.memory_bytes.saturating_add(other.memory_bytes);
        self.open_fds = self.open_fds.saturating_add(other.open_fds);
        self.cpu_time_ms = self.cpu_time_ms.saturating_add(other.cpu_time_ms);
        self.inflight_requests = self
            .inflight_requests
            .saturating_add(other.inflight_requests);
        self.requests_handled = self.requests_handled.saturating_add(other.requests_handled);
    }
}
