#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod engine;
pub mod error;
pub mod model;

pub use engine::PolicyEngine;
pub use error::{AccessDenied, PolicyError};
pub use model::{
    Action, Effect, PolicyDecision, PolicyRequest, PolicyRule, ResourceMatcher, SubjectMatcher,
};

#[cfg(test)]
mod tests {
    use whale_core::ComponentId;
    use whale_identity::{ComponentIdentity, CredentialKind, CredentialMetadata, Subject};

    use super::*;

    fn component_subject(id: u64, name: &str) -> Subject {
        let cid = ComponentId::try_from(id).unwrap();
        Subject::Component(ComponentIdentity::new(cid, name).unwrap())
    }

    #[test]
    fn empty_engine_denies_by_default() {
        let engine = PolicyEngine::new();
        let subject = component_subject(1, "serverd");
        let request = PolicyRequest::new(
            &subject,
            CredentialMetadata::new(CredentialKind::Internal),
            Action::Connect,
            "ipc://supervisord",
        );

        let decision = engine.evaluate(&request);
        assert!(!decision.is_allowed());
        assert_eq!(decision.effect, Effect::Deny);
        assert!(decision.matched_rule.is_none());
        assert!(engine.enforce(&request).is_err());
    }

    #[test]
    fn allows_matching_rule_with_required_credential() {
        let mut engine = PolicyEngine::new();
        let rule = PolicyRule::new(
            "allow-serverd-ipc",
            Effect::Allow,
            SubjectMatcher::ComponentName("serverd".to_string()),
            Action::Connect,
            ResourceMatcher::Prefix("ipc://".to_string()),
        )
        .unwrap()
        .with_required_credential(CredentialKind::Internal);
        engine.add_rule(rule).unwrap();

        let subject = component_subject(1, "serverd");
        let allowed_req = PolicyRequest::new(
            &subject,
            CredentialMetadata::new(CredentialKind::Internal),
            Action::Connect,
            "ipc://supervisord",
        );
        let decision = engine.enforce(&allowed_req).unwrap();
        assert!(decision.is_allowed());
        assert_eq!(decision.matched_rule.as_deref(), Some("allow-serverd-ipc"));

        // Missing or wrong credential is denied.
        let unauthenticated_req = PolicyRequest::new(
            &subject,
            CredentialMetadata::new(CredentialKind::None),
            Action::Connect,
            "ipc://supervisord",
        );
        assert!(engine.enforce(&unauthenticated_req).is_err());
    }

    #[test]
    fn explicit_deny_overrides_allow() {
        let mut engine = PolicyEngine::new();
        engine
            .add_rule(
                PolicyRule::new(
                    "allow-all-components-read",
                    Effect::Allow,
                    SubjectMatcher::AnyComponent,
                    Action::Read,
                    ResourceMatcher::Prefix("/".to_string()),
                )
                .unwrap(),
            )
            .unwrap();
        engine
            .add_rule(
                PolicyRule::new(
                    "deny-admin-path",
                    Effect::Deny,
                    SubjectMatcher::Any,
                    Action::Read,
                    ResourceMatcher::Prefix("/admin".to_string()),
                )
                .unwrap(),
            )
            .unwrap();

        let subject = component_subject(1, "serverd");
        let req = PolicyRequest::new(
            &subject,
            CredentialMetadata::new(CredentialKind::Token),
            Action::Read,
            "/admin/keys",
        );

        let decision = engine.evaluate(&req);
        assert!(!decision.is_allowed());
        assert_eq!(decision.matched_rule.as_deref(), Some("deny-admin-path"));
    }

    #[test]
    fn rejects_anonymous_subject_for_component_matcher() {
        let mut engine = PolicyEngine::new();
        engine
            .add_rule(
                PolicyRule::new(
                    "allow-components",
                    Effect::Allow,
                    SubjectMatcher::AnyComponent,
                    Action::Read,
                    ResourceMatcher::Exact("/health".to_string()),
                )
                .unwrap(),
            )
            .unwrap();

        let req = PolicyRequest::new(
            &Subject::Anonymous,
            CredentialMetadata::new(CredentialKind::None),
            Action::Read,
            "/health",
        );

        assert!(!engine.evaluate(&req).is_allowed());
    }

    #[test]
    fn rejects_duplicate_rule_ids() {
        let mut engine = PolicyEngine::new();
        let rule1 = PolicyRule::new(
            "dup",
            Effect::Allow,
            SubjectMatcher::Any,
            Action::Read,
            ResourceMatcher::Any,
        )
        .unwrap();
        let rule2 = rule1.clone();

        engine.add_rule(rule1).unwrap();
        assert!(matches!(
            engine.add_rule(rule2),
            Err(PolicyError::DuplicateRuleId(_))
        ));
    }
}
