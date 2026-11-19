
use std::{future::Future, pin::Pin};

use whale_core::WhaleResult;

/// Boxed future returned by lifecycle hooks.
pub type LifecycleFuture<'a> =
    Pin<Box<dyn Future<Output = WhaleResult<()>> + Send + 'a>>;

/// Defines asynchronous lifecycle operations for a component.
pub trait LifecycleHooks: Send {
    /// Prepare resources required by the component.
    fn initialize(&mut self) -> LifecycleFuture<'_>;

    /// Start component execution.
    fn start(&mut self) -> LifecycleFuture<'_>;

    /// Stop component execution.
    fn shutdown(&mut self) -> LifecycleFuture<'_>;
}

