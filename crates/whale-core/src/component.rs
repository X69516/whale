use crate::{ComponentId, ComponentLifecycle, LifecycleState, WhaleResult};

/// Represents a runtime component managed by Whale.
///
/// A component has a unique identifier, a static name and
/// an explicitly managed lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Component {
    id: ComponentId,
    name: &'static str,
    lifecycle: ComponentLifecycle,
}

impl Component {
    /// Creates a new component in the initializing state.
    pub const fn new(id: ComponentId, name: &'static str) -> Self {
        Self {
            id,
            name,
            lifecycle: ComponentLifecycle::new(),
        }
    }

    /// Returns the component identifier.
    pub const fn id(&self) -> ComponentId {
        self.id
    }

    /// Returns the component name.
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the current lifecycle state.
    pub const fn state(&self) -> LifecycleState {
        self.lifecycle.state()
    }

    /// Returns true if the component has reached a terminal state.
    pub const fn is_terminal(&self) -> bool {
        self.lifecycle.is_terminal()
    }

    /// Attempts to transition the component to another state.
    pub fn transition(&mut self, next: LifecycleState) -> WhaleResult<()> {
        self.lifecycle.transition(self.name, next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_component() -> Component {
        let id = ComponentId::try_from(42).unwrap();
        Component::new(id, "test-component")
    }

    #[test]
    fn creates_component_in_initializing_state() {
        let component = test_component();

        assert_eq!(component.id().get(), 42);
        assert_eq!(component.name(), "test-component");
        assert_eq!(component.state(), LifecycleState::Initializing);
        assert!(!component.is_terminal());
    }

    #[test]
    fn allows_valid_state_transitions() {
        let mut component = test_component();

        assert!(component.transition(LifecycleState::Ready).is_ok());

        assert!(component.transition(LifecycleState::ShuttingDown).is_ok());

        assert!(component.transition(LifecycleState::Stopped).is_ok());

        assert_eq!(component.state(), LifecycleState::Stopped);
        assert!(component.is_terminal());
    }

    #[test]
    fn rejects_invalid_state_transitions() {
        let mut component = test_component();

        let result = component.transition(LifecycleState::Stopped);

        assert!(result.is_err());
        assert_eq!(component.state(), LifecycleState::Initializing);
    }

    #[test]
    fn component_identity_is_preserved() {
        let component = test_component();

        assert_eq!(component.id().get(), 42);
        assert_eq!(component.name(), "test-component");
    }

    #[test]
    fn component_can_be_copied() {
        let component = test_component();
        let copied = component;

        assert_eq!(component, copied);
    }
}
