use whale_core::ComponentId;

/// Identifies a component inside the Whale runtime.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ComponentIdentity {
    id: ComponentId,
    name: String,
}

impl ComponentIdentity {
    pub fn new(id: ComponentId, name: impl Into<String>) -> Result<Self, crate::IdentityError> {
        let name = name.into();

        if name.trim().is_empty() {
            return Err(crate::IdentityError::EmptyName);
        }

        Ok(Self { id, name })
    }

    pub const fn id(&self) -> ComponentId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_component_identity() {
        let id = ComponentId::try_from(42).unwrap();

        let identity = ComponentIdentity::new(id, "serverd").unwrap();

        assert_eq!(identity.id(), id);
        assert_eq!(identity.name(), "serverd");
    }

    #[test]
    fn rejects_empty_name() {
        let id = ComponentId::try_from(1).unwrap();

        assert!(ComponentIdentity::new(id, " ").is_err());
    }
}
