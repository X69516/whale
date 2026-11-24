use std::collections::HashMap;

use whale_core::ComponentId;

use crate::component::Component;

#[derive(Debug, Default)]
pub struct ComponentRegistry {
    components: HashMap<ComponentId, Component>,
}

impl ComponentRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, component: Component) -> Result<(), RegistryError> {
        let id = component.id();

        if self.components.contains_key(&id) {
            return Err(RegistryError::AlreadyRegistered(id));
        }

        self.components.insert(id, component);

        Ok(())
    }

    pub fn get(&self, id: ComponentId) -> Option<&Component> {
        self.components.get(&id)
    }

    pub fn get_mut(&mut self, id: ComponentId) -> Option<&mut Component> {
        self.components.get_mut(&id)
    }

    pub fn unregister(&mut self, id: ComponentId) -> Option<Component> {
        self.components.remove(&id)
    }

    pub fn len(&self) -> usize {
        self.components.len()
    }

    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
    #[error("component {0} is already registered")]
    AlreadyRegistered(ComponentId),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    fn component(id: u64, name: &str) -> Component {
        Component::new(ComponentId::new(NonZeroU64::new(id).unwrap()), name)
    }

    #[test]
    fn registers_component() {
        let mut registry = ComponentRegistry::new();

        registry.register(component(1, "server")).unwrap();

        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn rejects_duplicate_ids() {
        let mut registry = ComponentRegistry::new();

        registry.register(component(1, "server")).unwrap();

        let result = registry.register(component(1, "worker"));

        assert!(matches!(result, Err(RegistryError::AlreadyRegistered(_))));
    }

    #[test]
    fn unregisters_component() {
        let mut registry = ComponentRegistry::new();

        let component = component(1, "server");
        let id = component.id();

        registry.register(component).unwrap();

        assert!(registry.unregister(id).is_some());
        assert!(registry.is_empty());
    }
}
