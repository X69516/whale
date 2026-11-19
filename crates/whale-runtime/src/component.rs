
use whale_core::{ComponentId, Lifecycle, LifecycleState};

/// Runtime representation of a managed component.
#[derive(Debug)]
pub struct Component {
    id: ComponentId,
    name: String,
    lifecycle: Lifecycle,
}

impl Component {
    pub fn new(id: ComponentId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            lifecycle: Lifecycle::new(),
        }
    }

    pub fn id(&self) -> ComponentId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn state(&self) -> LifecycleState {
        self.lifecycle.state()
    }

    pub fn transition(
        &mut self,
        next: LifecycleState,
    ) -> Result<(), whale_core::WhaleError> {
        self.lifecycle.transition(next)
    }
}

