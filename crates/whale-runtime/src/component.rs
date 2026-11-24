use whale_core::{ComponentId, ComponentLifecycle, LifecycleState};

/// Runtime representation of a managed component.
#[derive(Debug)]
pub struct Component {
    id: ComponentId,
    name: String,
    lifecycle: ComponentLifecycle,
}

impl Component {
    /// Creates a new managed component in the initializing state.
    pub fn new(id: ComponentId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            lifecycle: ComponentLifecycle::new(),
        }
    }

    /// Returns the component identifier.
    pub fn id(&self) -> ComponentId {
        self.id
    }

    /// Returns the component name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the current lifecycle state.
    pub fn state(&self) -> LifecycleState {
        self.lifecycle.state()
    }

    /// Transitions the component lifecycle to `next`.
    pub fn transition(&mut self, next: LifecycleState) -> Result<(), whale_core::WhaleError> {
        self.lifecycle.transition("runtime_component", next)
    }
}
