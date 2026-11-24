/// Describes the type of credential presented by a subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CredentialKind {
    None,
    Token,
    Certificate,
    Internal,
}

/// Metadata describing presented credentials.
///
/// This structure does not contain secret material.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CredentialMetadata {
    kind: CredentialKind,
}

impl CredentialMetadata {
    pub const fn new(kind: CredentialKind) -> Self {
        Self { kind }
    }

    pub const fn kind(&self) -> CredentialKind {
        self.kind
    }

    pub const fn is_anonymous(&self) -> bool {
        matches!(self.kind, CredentialKind::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_token_metadata() {
        let credential = CredentialMetadata::new(CredentialKind::Token);

        assert_eq!(credential.kind(), CredentialKind::Token);
        assert!(!credential.is_anonymous());
    }

    #[test]
    fn identifies_missing_credentials() {
        let credential = CredentialMetadata::new(CredentialKind::None);

        assert!(credential.is_anonymous());
    }
}
