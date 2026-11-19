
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

    pub fn register(
        &mut self,
        component: Component,
    ) -> Result<(), RegistryError> {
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

