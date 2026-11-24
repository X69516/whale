use whale_core::ComponentId;
use whale_identity::{CredentialKind, CredentialMetadata, Subject};

use crate::error::PolicyError;

/// Operation requested by a subject on a target resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Read,
    Write,
    Execute,
    Manage,
    Connect,
}

/// Authorization decision outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effect {
    Allow,
    Deny,
}

/// Predicate matching the requesting [`Subject`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectMatcher {
    /// Matches any subject, including anonymous callers.
    Any,
    /// Matches any identified component subject, excluding anonymous callers.
    AnyComponent,
    /// Matches a component with a specific [`ComponentId`].
    ComponentId(ComponentId),
    /// Matches a component with a specific static/configured name.
    ComponentName(String),
}

impl SubjectMatcher {
    pub fn matches(&self, subject: &Subject) -> bool {
        match (self, subject) {
            (Self::Any, _) => true,
            (Self::AnyComponent, Subject::Component(_)) => true,
            (Self::ComponentId(expected), Subject::Component(identity)) => {
                identity.id() == *expected
            }
            (Self::ComponentName(expected), Subject::Component(identity)) => {
                identity.name() == expected
            }
            _ => false,
        }
    }
}

/// Predicate matching a resource identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceMatcher {
    Any,
    Exact(String),
    Prefix(String),
}

impl ResourceMatcher {
    pub fn validate(&self) -> Result<(), PolicyError> {
        match self {
            Self::Any => Ok(()),
            Self::Exact(value) | Self::Prefix(value) if value.trim().is_empty() => {
                Err(PolicyError::EmptyResource)
            }
            Self::Exact(_) | Self::Prefix(_) => Ok(()),
        }
    }

    pub fn matches(&self, resource: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Exact(expected) => resource == expected,
            Self::Prefix(prefix) => resource.starts_with(prefix),
        }
    }
}

/// Single authorization rule evaluated by [`crate::PolicyEngine`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyRule {
    pub id: String,
    pub effect: Effect,
    pub subject: SubjectMatcher,
    pub action: Action,
    pub resource: ResourceMatcher,
    pub required_credential: Option<CredentialKind>,
}

impl PolicyRule {
    /// Creates a new policy rule and validates its fields.
    pub fn new(
        id: impl Into<String>,
        effect: Effect,
        subject: SubjectMatcher,
        action: Action,
        resource: ResourceMatcher,
    ) -> Result<Self, PolicyError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(PolicyError::EmptyRuleId);
        }
        resource.validate()?;

        Ok(Self {
            id,
            effect,
            subject,
            action,
            resource,
            required_credential: None,
        })
    }

    /// Requires a specific non-anonymous credential kind for this rule to match.
    pub fn with_required_credential(mut self, kind: CredentialKind) -> Self {
        self.required_credential = Some(kind);
        self
    }

    pub(crate) fn matches(&self, request: &PolicyRequest<'_>) -> bool {
        if self.action != request.action {
            return false;
        }

        if !self.subject.matches(request.subject) {
            return false;
        }

        if !self.resource.matches(request.resource) {
            return false;
        }

        if let Some(required) = self.required_credential
            && (request.credential.is_anonymous() || request.credential.kind() != required)
        {
            return false;
        }

        true
    }
}

/// Input context passed to [`crate::PolicyEngine::evaluate`].
#[derive(Debug, Clone)]
pub struct PolicyRequest<'a> {
    pub subject: &'a Subject,
    pub credential: CredentialMetadata,
    pub action: Action,
    pub resource: &'a str,
}

impl<'a> PolicyRequest<'a> {
    pub fn new(
        subject: &'a Subject,
        credential: CredentialMetadata,
        action: Action,
        resource: &'a str,
    ) -> Self {
        Self {
            subject,
            credential,
            action,
            resource,
        }
    }
}

/// Auditable result of a policy evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyDecision {
    pub effect: Effect,
    pub matched_rule: Option<String>,
    pub reason: &'static str,
}

impl PolicyDecision {
    pub const fn is_allowed(&self) -> bool {
        matches!(self.effect, Effect::Allow)
    }
}
