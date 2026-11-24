use whale_config::ConfigError;
use whale_worker::{WorkerError, WorkerId};

/// Errors produced by worker registry and supervision operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SupervisorError {
    #[error("invalid supervisor configuration: {0}")]
    Config(#[from] ConfigError),

    #[error("worker {0} is already registered")]
    AlreadyRegistered(WorkerId),

    #[error("worker {0} was not found")]
    WorkerNotFound(WorkerId),

    #[error("worker capacity limit reached (max_workers={max_workers})")]
    CapacityReached { max_workers: usize },

    #[error("cannot unregister active worker {0} while in non-terminal state")]
    WorkerStillActive(WorkerId),

    #[error(transparent)]
    Worker(#[from] WorkerError),
}
