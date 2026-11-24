use whale_core::{LifecycleState, WhaleError};

use crate::{component::Component, lifecycle::LifecycleHooks};

/// Wraps a [`Component`] together with its asynchronous [`LifecycleHooks`].
#[derive(Debug)]
pub struct ManagedComponent<H> {
    component: Component,
    hooks: H,
}

impl<H> ManagedComponent<H>
where
    H: LifecycleHooks,
{
    /// Creates a new managed component in the initializing state.
    pub fn new(component: Component, hooks: H) -> Self {
        Self { component, hooks }
    }

    /// Returns a shared reference to the underlying component metadata and state.
    pub fn component(&self) -> &Component {
        &self.component
    }

    /// Runs the initialization hook and transitions the component to [`LifecycleState::Ready`].
    pub async fn initialize(&mut self) -> Result<(), WhaleError> {
        if let Err(error) = self.hooks.initialize().await {
            let _ = self.component.transition(LifecycleState::Failed);
            return Err(error);
        }

        self.component.transition(LifecycleState::Ready)?;

        Ok(())
    }

    /// Transitions the component to [`LifecycleState::Running`] and executes its start hook.
    pub async fn start(&mut self) -> Result<(), WhaleError> {
        self.component.transition(LifecycleState::Running)?;

        if let Err(error) = self.hooks.start().await {
            let _ = self.component.transition(LifecycleState::Failed);
            return Err(error);
        }

        Ok(())
    }

    /// Transitions the component through [`LifecycleState::ShuttingDown`] to [`LifecycleState::Stopped`].
    pub async fn shutdown(&mut self) -> Result<(), WhaleError> {
        self.component.transition(LifecycleState::ShuttingDown)?;

        if let Err(error) = self.hooks.shutdown().await {
            let _ = self.component.transition(LifecycleState::Failed);
            return Err(error);
        }

        self.component.transition(LifecycleState::Stopped)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lifecycle::LifecycleFuture;
    use std::num::NonZeroU64;

    #[derive(Debug, Default)]
    struct TestHooks {
        initialized: bool,
        started: bool,
        stopped: bool,
        fail_start: bool,
    }

    impl LifecycleHooks for TestHooks {
        fn initialize(&mut self) -> LifecycleFuture<'_> {
            Box::pin(async move {
                self.initialized = true;
                Ok(())
            })
        }

        fn start(&mut self) -> LifecycleFuture<'_> {
            Box::pin(async move {
                if self.fail_start {
                    return Err(WhaleError::Internal {
                        component: "test-component",
                        reason: "simulated start failure",
                    });
                }

                self.started = true;
                Ok(())
            })
        }

        fn shutdown(&mut self) -> LifecycleFuture<'_> {
            Box::pin(async move {
                self.stopped = true;
                Ok(())
            })
        }
    }

    fn create_component() -> Component {
        Component::new(
            whale_core::ComponentId::new(NonZeroU64::new(1).unwrap()),
            "test-component",
        )
    }

    #[tokio::test]
    async fn initializes_component() {
        let hooks = TestHooks::default();

        let mut managed = ManagedComponent::new(create_component(), hooks);

        managed.initialize().await.unwrap();

        assert_eq!(managed.component().state(), LifecycleState::Ready);
    }

    #[tokio::test]
    async fn executes_start_hook() {
        let mut managed = ManagedComponent::new(create_component(), TestHooks::default());

        managed.initialize().await.unwrap();
        managed.start().await.unwrap();

        assert_eq!(managed.component().state(), LifecycleState::Running);
    }

    #[tokio::test]
    async fn rejects_start_before_initialization() {
        let mut managed = ManagedComponent::new(create_component(), TestHooks::default());

        assert!(managed.start().await.is_err());
        assert_eq!(managed.component().state(), LifecycleState::Initializing);
    }

    #[tokio::test]
    async fn transitions_to_failed_when_start_hook_fails() {
        let hooks = TestHooks {
            fail_start: true,
            ..TestHooks::default()
        };
        let mut managed = ManagedComponent::new(create_component(), hooks);

        managed.initialize().await.unwrap();
        assert!(managed.start().await.is_err());
        assert_eq!(managed.component().state(), LifecycleState::Failed);
    }

    #[tokio::test]
    async fn shuts_down_component() {
        let mut managed = ManagedComponent::new(create_component(), TestHooks::default());

        managed.initialize().await.unwrap();
        managed.start().await.unwrap();
        managed.shutdown().await.unwrap();

        assert_eq!(managed.component().state(), LifecycleState::Stopped);
    }
}
