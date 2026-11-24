use crate::ComponentIdentity;

/// Represents an entity performing an operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Subject {
    Component(ComponentIdentity),
    Anonymous,
}

impl Subject {
    pub const fn is_anonymous(&self) -> bool {
        matches!(self, Self::Anonymous)
    }

    pub const fn component(&self) -> Option<&ComponentIdentity> {
        match self {
            Self::Component(identity) => Some(identity),
            Self::Anonymous => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use whale_core::ComponentId;

    #[test]
    fn identifies_anonymous_subject() {
        let subject = Subject::Anonymous;

        assert!(subject.is_anonymous());
        assert!(subject.component().is_none());
    }

    #[test]
    fn identifies_component_subject() {
        let id = ComponentId::try_from(1).unwrap();
        let identity = ComponentIdentity::new(id, "serverd").unwrap();

        let subject = Subject::Component(identity);

        assert!(!subject.is_anonymous());
        assert!(subject.component().is_some());
    }
}
