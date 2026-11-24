use std::collections::BTreeSet;

use crate::error::RouterError;

/// Fine-grained capabilities required to invoke routed endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Capability {
    PublicRead,
    HealthRead,
    StatusRead,
    AdminManage,
    IpcDispatch,
}

/// Set of capabilities granted to a request or component context.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapabilitySet {
    granted: BTreeSet<Capability>,
}

impl CapabilitySet {
    /// Creates an empty capability set (no permissions granted).
    pub fn empty() -> Self {
        Self::default()
    }

    /// Creates a capability set granting only public read/health access.
    pub fn public_defaults() -> Self {
        let mut set = Self::empty();
        set.grant(Capability::PublicRead);
        set.grant(Capability::HealthRead);
        set
    }

    /// Grants `capability` to this set.
    pub fn grant(&mut self, capability: Capability) {
        self.granted.insert(capability);
    }

    /// Returns `true` if `capability` is present in the set.
    pub fn has(&self, capability: Capability) -> bool {
        self.granted.contains(&capability)
    }

    /// Verifies that `capability` is present, failing closed otherwise.
    pub fn require(&self, capability: Capability) -> Result<(), RouterError> {
        if self.has(capability) {
            Ok(())
        } else {
            Err(RouterError::MissingCapability {
                required: capability,
            })
        }
    }
}
