use whale_audit::{AuditError, AuditEvent, AuditRecorder, AuditSink, AuditSource};
use whale_core::ComponentId;
use whale_http::{Header, HttpRequest, HttpVersion, Method, StatusCode};
use whale_identity::{ComponentIdentity, CredentialKind, CredentialMetadata, Subject};
use whale_policy::{Action, Effect, PolicyEngine, PolicyRule, ResourceMatcher, SubjectMatcher};
use whale_router::{
    Capability, CapabilitySet, RequestContext, Route, RouteMatcher, RouteOutcome, Router,
};

#[derive(Debug)]
struct FailingAuditSink;

impl AuditSink for FailingAuditSink {
    fn record(&self, _event: &AuditEvent) -> Result<(), AuditError> {
        Err(AuditError::SinkUnavailable { sink: "test" })
    }
}

fn req(method: Method, target: &str) -> HttpRequest {
    HttpRequest {
        method,
        target: target.to_string(),
        version: HttpVersion::Http11,
        headers: vec![Header::new("Host", "localhost").unwrap()],
        body: Vec::new(),
    }
}

#[test]
fn explicit_deny_blocks_even_with_valid_capability_and_failing_sink_does_not_bypass() {
    let mut router = Router::new();
    router
        .register(
            Route::new(
                "admin-read",
                Method::Get,
                RouteMatcher::Prefix("/admin".to_string()),
                Action::Read,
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
                "allow-admin",
                Effect::Allow,
                SubjectMatcher::AnyComponent,
                Action::Read,
                ResourceMatcher::Prefix("/admin".to_string()),
            )
            .unwrap(),
        )
        .unwrap();
    policy
        .add_rule(
            PolicyRule::new(
                "deny-secrets",
                Effect::Deny,
                SubjectMatcher::Any,
                Action::Read,
                ResourceMatcher::Prefix("/admin/secrets".to_string()),
            )
            .unwrap(),
        )
        .unwrap();

    let cid = ComponentId::try_from(10).unwrap();
    let subject = Subject::Component(ComponentIdentity::new(cid, "ops").unwrap());
    let mut caps = CapabilitySet::empty();
    caps.grant(Capability::AdminManage);

    let ctx = RequestContext::new(
        &subject,
        CredentialMetadata::new(CredentialKind::Token),
        &caps,
    );
    let audit = AuditRecorder::new(FailingAuditSink);
    let source = AuditSource::new(cid);

    let outcome = router.authorize(
        &req(Method::Get, "/admin/secrets/key"),
        &ctx,
        &policy,
        &audit,
        source,
    );

    assert!(matches!(
        outcome,
        RouteOutcome::Denied {
            status: StatusCode::FORBIDDEN,
            reason: "explicit deny rule matched",
            ..
        }
    ));
}
