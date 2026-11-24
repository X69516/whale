use whale_core::WhaleError;

/// Errors produced by worker specification, resource accounting, or lifecycle operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WorkerError {
    #[error("worker name cannot be empty")]
    EmptyName,

    #[error("invalid worker resource budget: {0}")]
    InvalidBudget(&'static str),

    #[error("worker exceeded {resource} budget (actual={actual}, limit={limit})")]
    BudgetExceeded {
        resource: &'static str,
        actual: u64,
        limit: u64,
    },

    #[error("worker '{worker}' exceeded restart limit ({limit})")]
    RestartLimitExceeded { worker: String, limit: u32 },

    #[error("worker lifecycle error: {0}")]
    Lifecycle(#[from] WhaleError),
}
