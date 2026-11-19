
use whale_core::{ComponentId, LifecycleState};

use crate::{
    component::Component,
    registry::{ComponentRegistry, RegistryError},
};

/// Coordinates the lifecycle of registered runtime components.
#[derive(Debug, Default)]
pub struct ComponentManager {
    registry: ComponentRegistry,
}

impl ComponentManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a new component.
    pub fn register(
        &mut self,
        component: Component,
    ) -> Result<(), ManagerError> {
        self.registry.register(component)?;
        Ok(())
    }

    /// Returns a reference to a registered component.
    pub fn get(&self, id: ComponentId) -> Option<&Component> {
        self.registry.get(id)
    }

    /// Returns the current lifecycle state of a component.
    pub fn state(
        &self,
        id: ComponentId,
    ) -> Result<LifecycleState, ManagerError> {
        self.registry
            .get(id)
            .map(Component::state)
            .ok_or(ManagerError::ComponentNotFound(id))
    }

    /// Transitions a component to another lifecycle state.
    pub fn transition(
        &mut self,
        id: ComponentId,
        next: LifecycleState,
    ) -> Result<(), ManagerError> {
        let component = self
            .registry
            .get_mut(id)
            .ok_or(ManagerError::ComponentNotFound(id))?;

        component.transition(next)?;

        Ok(())
    }

    /// Removes a component from the registry.
    pub fn unregister(
        &mut self,
        id: ComponentId,
    ) -> Result<Component, ManagerError> {
        self.registry
            .unregister(id)
            .ok_or(ManagerError::ComponentNotFound(id))
    }

    pub fn len(&self) -> usize {
        self.registry.len()
    }

    pub fn is_empty(&self) -> bool {
        self.registry.is_empty()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ManagerError {
    #[error("component {0} was not found")]
    ComponentNotFound(ComponentId),

    #[error(transparent)]
    Registry(#[from] RegistryError),

    #[error(transparent)]
    Lifecycle(#[from] whale_core::WhaleError),
}



#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    fn component(id: u64, name: &str) -> Component {
        Component::new(
            ComponentId::new(NonZeroU64::new(id).unwrap()),
            name,
        )
    }

    fn component_id(id: u64) -> ComponentId {
        ComponentId::new(NonZeroU64::new(id).unwrap())
    }

    #[test]
    fn registers_and_retrieves_component() {
        let mut manager = ComponentManager::new();

        manager.register(component(1, "server")).unwrap();

        let registered = manager.get(component_id(1)).unwrap();

        assert_eq!(registered.name(), "server");
        assert_eq!(manager.len(), 1);
    }

    #[test]
    fn transitions_component_state() {
        let mut manager = ComponentManager::new();

        manager.register(component(1, "server")).unwrap();

        manager
            .transition(component_id(1), LifecycleState::Ready)
            .unwrap();

        assert_eq!(
            manager.state(component_id(1)).unwrap(),
            LifecycleState::Ready
        );
    }

    #[test]
    fn rejects_unknown_component() {
        let manager = ComponentManager::new();

        assert!(matches!(
            manager.state(component_id(99)),
            Err(ManagerError::ComponentNotFound(_))
        ));
    }

    #[test]
    fn rejects_duplicate_registration() {
        let mut manager = ComponentManager::new();

        manager.register(component(1, "server")).unwrap();

        assert!(matches!(
            manager.register(component(1, "worker")),
            Err(ManagerError::Registry(
                RegistryError::AlreadyRegistered(_)
            ))
        ));
    }

    #[test]
    fn unregisters_component() {
        let mut manager = ComponentManager::new();

        manager.register(component(1, "server")).unwrap();

        let removed = manager.unregister(component_id(1)).unwrap();

        assert_eq!(removed.name(), "server");
        assert!(manager.is_empty());
    }
}

