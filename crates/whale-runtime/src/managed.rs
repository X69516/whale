
use whale_core::{LifecycleState, WhaleError};

use crate::{
    component::Component,
    lifecycle::LifecycleHooks,
};

#[derive(Debug)]
pub struct ManagedComponent<H> {
    component: Component,
    hooks: H,
}

impl<H> ManagedComponent<H>
where
    H: LifecycleHooks,
{
    pub fn new(component: Component, hooks: H) -> Self {
        Self { component, hooks }
    }

    pub fn component(&self) -> &Component {
        &self.component
    }

    pub async fn initialize(&mut self) -> Result<(), WhaleError> {
        self.hooks.initialize().await?;

        self.component.transition(LifecycleState::Ready)?;

        Ok(())
    }

    pub async fn start(&mut self) -> Result<(), WhaleError> {
        self.hooks.start().await?;

        // The existing LifecycleState model does not yet
        // define a Running state, so Ready is retained.
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<(), WhaleError> {
        self.component.transition(LifecycleState::ShuttingDown)?;

        self.hooks.shutdown().await?;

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
            whale_core::ComponentId::new(
                NonZeroU64::new(1).unwrap()
            ),
            "test-component",
        )
    }

    #[tokio::test]
    async fn initializes_component() {
        let hooks = TestHooks::default();

        let mut managed =
            ManagedComponent::new(create_component(), hooks);

        managed.initialize().await.unwrap();

        assert_eq!(
            managed.component().state(),
            LifecycleState::Ready
        );
    }

    #[tokio::test]
    async fn executes_start_hook() {
        let mut managed = ManagedComponent::new(
            create_component(),
            TestHooks::default(),
        );

        managed.start().await.unwrap();
    }

    #[tokio::test]
    async fn shuts_down_component() {
        let mut managed = ManagedComponent::new(
            create_component(),
            TestHooks::default(),
        );

        managed.initialize().await.unwrap();
        managed.shutdown().await.unwrap();

        assert_eq!(
            managed.component().state(),
            LifecycleState::Stopped
        );
    }
}

