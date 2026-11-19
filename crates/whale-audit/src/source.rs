use whale_core::ComponentId;

/// Identifies the component that generated an audit event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuditSource {
    component_id: ComponentId,
}

impl AuditSource {
    pub const fn new(component_id: ComponentId) -> Self {
        Self { component_id }
    }

    pub const fn component_id(&self) -> ComponentId {
        self.component_id
    }
}
