use std::time::SystemTime;

use crate::{severity::AuditSeverity, source::AuditSource};

/// Type of security or lifecycle event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuditEventKind {
    ApplicationStarted,
    ApplicationStopped,

    ConfigurationLoaded,
    ConfigurationRejected,

    AccessGranted,
    AccessDenied,

    PolicyEvaluationFailed,

    ComponentFailure,
}

/// Immutable audit event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEvent {
    timestamp: SystemTime,
    source: AuditSource,
    severity: AuditSeverity,
    kind: AuditEventKind,
}

impl AuditEvent {
    pub fn new(source: AuditSource, severity: AuditSeverity, kind: AuditEventKind) -> Self {
        Self {
            timestamp: SystemTime::now(),
            source,
            severity,
            kind,
        }
    }

    pub const fn source(&self) -> AuditSource {
        self.source
    }

    pub const fn severity(&self) -> AuditSeverity {
        self.severity
    }

    pub const fn kind(&self) -> AuditEventKind {
        self.kind
    }

    pub const fn timestamp(&self) -> SystemTime {
        self.timestamp
    }
}
