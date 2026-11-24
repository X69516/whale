#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod capability;
pub mod error;
pub mod route;
pub mod router;

pub use capability::{Capability, CapabilitySet};
pub use error::RouterError;
pub use route::{Route, RouteMatcher};
pub use router::{RequestContext, RouteOutcome, Router};

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use whale_audit::{
        AuditError, AuditEvent, AuditEventKind, AuditRecorder, AuditSink, AuditSource,
    };
    use whale_core::ComponentId;
    use whale_http::{Header, HttpRequest, HttpVersion, Method, StatusCode};
    use whale_identity::{ComponentIdentity, CredentialKind, CredentialMetadata, Subject};
    use whale_policy::{Action, Effect, PolicyEngine, PolicyRule, ResourceMatcher, SubjectMatcher};

    use super::*;

    #[derive(Debug, Default)]
    struct MemoryAuditSink {
        events: Mutex<Vec<AuditEvent>>,
    }

    impl AuditSink for MemoryAuditSink {
        fn record(&self, event: &AuditEvent) -> Result<(), AuditError> {
            self.events.lock().unwrap().push(event.clone());
            Ok(())
        }
    }

    fn request(method: Method, target: &str) -> HttpRequest {
        HttpRequest {
            method,
            target: target.to_string(),
            version: HttpVersion::Http11,
            headers: vec![Header::new("Host", "localhost").unwrap()],
            body: Vec::new(),
        }
    }

    fn setup_router_and_policy() -> (Router, PolicyEngine) {
        let mut router = Router::new();
        router
            .register(
                Route::new(
                    "health",
                    Method::Get,
                    RouteMatcher::Exact("/health".to_string()),
                    Action::Read,
                    Capability::HealthRead,
                )
                .unwrap(),
            )
            .unwrap();
        router
            .register(
                Route::new(
                    "admin",
                    Method::Get,
                    RouteMatcher::Prefix("/admin".to_string()),
                    Action::Manage,
                    Capability::AdminManage,
                )
                .unwrap()
                .requiring_authentication(),
            )
            .unwrap();

        let mut policy = PolicyEngine::new();
        policy
            .add_rule(
                PolicyRule::new(
                    "allow-health",
                    Effect::Allow,
                    SubjectMatcher::Any,
                    Action::Read,
                    ResourceMatcher::Exact("/health".to_string()),
                )
                .unwrap(),
            )
            .unwrap();
        policy
            .add_rule(
                PolicyRule::new(
                    "allow-admin",
                    Effect::Allow,
                    SubjectMatcher::AnyComponent,
                    Action::Manage,
                    ResourceMatcher::Prefix("/admin".to_string()),
                )
                .unwrap()
                .with_required_credential(CredentialKind::Token),
            )
            .unwrap();

        (router, policy)
    }

    #[test]
    fn allows_authorized_request_and_records_audit_event() {
        let (router, policy) = setup_router_and_policy();
        let recorder = AuditRecorder::new(MemoryAuditSink::default());
        let source = AuditSource::new(ComponentId::try_from(1).unwrap());
        let caps = CapabilitySet::public_defaults();
        let ctx = RequestContext::new(
            &Subject::Anonymous,
            CredentialMetadata::new(CredentialKind::None),
            &caps,
        );

        let outcome = router.authorize(
            &request(Method::Get, "/health"),
            &ctx,
            &policy,
            &recorder,
            source,
        );
        assert!(matches!(outcome, RouteOutcome::Allowed { route_id, .. } if route_id == "health"));

        let events = recorder.sink().events.lock().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].kind(), AuditEventKind::AccessGranted);
    }

    #[test]
    fn denies_unauthenticated_and_missing_capability_requests() {
        let (router, policy) = setup_router_and_policy();
        let recorder = AuditRecorder::new(MemoryAuditSink::default());
        let source = AuditSource::new(ComponentId::try_from(1).unwrap());

        // Anonymous request to authenticated admin route -> 401
        let caps = CapabilitySet::public_defaults();
        let anon_ctx = RequestContext::new(
            &Subject::Anonymous,
            CredentialMetadata::new(CredentialKind::None),
            &caps,
        );
        let outcome = router.authorize(
            &request(Method::Get, "/admin/users"),
            &anon_ctx,
            &policy,
            &recorder,
            source,
        );
        assert!(matches!(
            outcome,
            RouteOutcome::Denied {
                status: StatusCode::UNAUTHORIZED,
                ..
            }
        ));

        // Authenticated subject lacking AdminManage capability -> 403
        let id = ComponentId::try_from(2).unwrap();
        let subject = Subject::Component(ComponentIdentity::new(id, "operator").unwrap());
        let auth_ctx = RequestContext::new(
            &subject,
            CredentialMetadata::new(CredentialKind::Token),
            &caps,
        );
        let outcome = router.authorize(
            &request(Method::Get, "/admin/users"),
            &auth_ctx,
            &policy,
            &recorder,
            source,
        );
        assert!(matches!(
            outcome,
            RouteOutcome::Denied {
                status: StatusCode::FORBIDDEN,
                reason: "missing required capability",
                ..
            }
        ));

        // Granting AdminManage capability -> Allowed
        let mut admin_caps = CapabilitySet::public_defaults();
        admin_caps.grant(Capability::AdminManage);
        let admin_ctx = RequestContext::new(
            &subject,
            CredentialMetadata::new(CredentialKind::Token),
            &admin_caps,
        );
        let outcome = router.authorize(
            &request(Method::Get, "/admin/users"),
            &admin_ctx,
            &policy,
            &recorder,
            source,
        );
        assert!(matches!(outcome, RouteOutcome::Allowed { route_id, .. } if route_id == "admin"));

        let events = recorder.sink().events.lock().unwrap();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].kind(), AuditEventKind::AccessDenied);
        assert_eq!(events[1].kind(), AuditEventKind::AccessDenied);
        assert_eq!(events[2].kind(), AuditEventKind::AccessGranted);
    }

    #[test]
    fn returns_not_found_for_unmatched_routes() {
        let (router, policy) = setup_router_and_policy();
        let recorder = AuditRecorder::new(MemoryAuditSink::default());
        let source = AuditSource::new(ComponentId::try_from(1).unwrap());
        let caps = CapabilitySet::public_defaults();
        let ctx = RequestContext::new(
            &Subject::Anonymous,
            CredentialMetadata::new(CredentialKind::None),
            &caps,
        );

        let outcome = router.authorize(
            &request(Method::Get, "/unknown"),
            &ctx,
            &policy,
            &recorder,
            source,
        );
        assert_eq!(outcome, RouteOutcome::NotFound);
    }

    #[test]
    fn rejects_duplicate_routes_and_traversal_paths() {
        let mut router = Router::new();
        let route = Route::new(
            "health",
            Method::Get,
            RouteMatcher::Exact("/health".to_string()),
            Action::Read,
            Capability::HealthRead,
        )
        .unwrap();
        router.register(route.clone()).unwrap();
        assert!(matches!(
            router.register(route),
            Err(RouterError::DuplicateRoute { .. })
        ));

        assert!(matches!(
            Route::new(
                "bad",
                Method::Get,
                RouteMatcher::Prefix("/../etc".to_string()),
                Action::Read,
                Capability::PublicRead,
            ),
            Err(RouterError::InvalidPath(_))
        ));
    }
}
