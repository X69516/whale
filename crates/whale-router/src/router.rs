use whale_audit::{
    AuditEvent, AuditEventKind, AuditRecorder, AuditSeverity, AuditSink, AuditSource,
};
use whale_http::{HttpRequest, StatusCode};
use whale_identity::{CredentialMetadata, Subject};
use whale_policy::{PolicyDecision, PolicyEngine, PolicyRequest};

use crate::{capability::CapabilitySet, error::RouterError, route::Route};

/// Security context attached to an incoming request for routing and authorization.
#[derive(Debug, Clone)]
pub struct RequestContext<'a> {
    pub subject: &'a Subject,
    pub credential: CredentialMetadata,
    pub capabilities: &'a CapabilitySet,
}

impl<'a> RequestContext<'a> {
    pub fn new(
        subject: &'a Subject,
        credential: CredentialMetadata,
        capabilities: &'a CapabilitySet,
    ) -> Self {
        Self {
            subject,
            credential,
            capabilities,
        }
    }
}

/// Result of routing and Zero Trust authorization for a single HTTP request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteOutcome {
    Allowed {
        route_id: String,
        decision: PolicyDecision,
    },
    Denied {
        route_id: String,
        status: StatusCode,
        reason: &'static str,
    },
    NotFound,
}

/// Zero Trust HTTP router combining path matching, capability checks,
/// default-deny policy enforcement, and security auditing.
#[derive(Debug, Default, Clone)]
pub struct Router {
    routes: Vec<Route>,
}

impl Router {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a validated [`Route`], rejecting duplicate `(method, pattern)` pairs.
    pub fn register(&mut self, route: Route) -> Result<(), RouterError> {
        route.matcher.validate()?;

        let duplicate = self
            .routes
            .iter()
            .any(|existing| existing.method == route.method && existing.matcher == route.matcher);

        if duplicate {
            return Err(RouterError::DuplicateRoute {
                method: route.method,
                path: route.matcher.pattern().to_string(),
            });
        }

        self.routes.push(route);
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.routes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.routes.is_empty()
    }

    /// Matches `request` against registered routes and enforces authentication,
    /// capability requirements, and [`PolicyEngine`] rules, recording an audit event
    /// for every authorization decision.
    pub fn authorize<S: AuditSink>(
        &self,
        request: &HttpRequest,
        context: &RequestContext<'_>,
        policy: &PolicyEngine,
        audit: &AuditRecorder<S>,
        audit_source: AuditSource,
    ) -> RouteOutcome {
        let path = request.path();

        let Some(route) = self
            .routes
            .iter()
            .find(|route| route.matches(request.method, path))
        else {
            return RouteOutcome::NotFound;
        };

        if route.require_authenticated
            && (context.subject.is_anonymous() || context.credential.is_anonymous())
        {
            let _ = audit.record(&AuditEvent::new(
                audit_source,
                AuditSeverity::Warning,
                AuditEventKind::AccessDenied,
            ));

            return RouteOutcome::Denied {
                route_id: route.id.clone(),
                status: StatusCode::UNAUTHORIZED,
                reason: "authentication required",
            };
        }

        if context
            .capabilities
            .require(route.required_capability)
            .is_err()
        {
            let _ = audit.record(&AuditEvent::new(
                audit_source,
                AuditSeverity::Warning,
                AuditEventKind::AccessDenied,
            ));

            return RouteOutcome::Denied {
                route_id: route.id.clone(),
                status: StatusCode::FORBIDDEN,
                reason: "missing required capability",
            };
        }

        let policy_request =
            PolicyRequest::new(context.subject, context.credential, route.action, path);

        match policy.enforce(&policy_request) {
            Ok(decision) => {
                let _ = audit.record(&AuditEvent::new(
                    audit_source,
                    AuditSeverity::Info,
                    AuditEventKind::AccessGranted,
                ));

                RouteOutcome::Allowed {
                    route_id: route.id.clone(),
                    decision,
                }
            }
            Err(denied) => {
                let _ = audit.record(&AuditEvent::new(
                    audit_source,
                    AuditSeverity::Warning,
                    AuditEventKind::AccessDenied,
                ));

                RouteOutcome::Denied {
                    route_id: route.id.clone(),
                    status: StatusCode::FORBIDDEN,
                    reason: denied.reason,
                }
            }
        }
    }
}
