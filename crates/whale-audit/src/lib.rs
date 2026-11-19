#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod error;
pub mod event;
pub mod recorder;
pub mod severity;
pub mod sink;
pub mod source;

pub use error::AuditError;
pub use event::{AuditEvent, AuditEventKind};
pub use recorder::AuditRecorder;
pub use severity::AuditSeverity;
pub use sink::AuditSink;
pub use source::AuditSource;

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use whale_core::ComponentId;

    #[derive(Debug, Default)]
    struct MemorySink {
        events: Mutex<Vec<AuditEvent>>,
    }

    impl AuditSink for MemorySink {
        fn record(&self, event: &AuditEvent) -> Result<(), AuditError> {
            let mut events = self.events.lock().map_err(|_| AuditError::WriteFailed {
                sink: "memory",
                reason: "lock poisoned",
            })?;

            events.push(event.clone());

            Ok(())
        }
    }

    #[test]
    fn creates_audit_event() {
        let id = ComponentId::try_from(1).unwrap();
        let source = AuditSource::new(id);

        let event = AuditEvent::new(
            source,
            AuditSeverity::Info,
            AuditEventKind::ApplicationStarted,
        );

        assert_eq!(event.source(), source);
        assert_eq!(event.severity(), AuditSeverity::Info);
        assert_eq!(event.kind(), AuditEventKind::ApplicationStarted);
    }

    #[test]
    fn recorder_writes_events_to_sink() {
        let recorder = AuditRecorder::new(MemorySink::default());

        let id = ComponentId::try_from(42).unwrap();

        let event = AuditEvent::new(
            AuditSource::new(id),
            AuditSeverity::Warning,
            AuditEventKind::AccessDenied,
        );

        assert!(recorder.record(&event).is_ok());

        let events = recorder.sink().events.lock().unwrap();

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].kind(), AuditEventKind::AccessDenied);
    }

    #[test]
    fn sink_errors_are_propagated() {
        #[derive(Debug)]
        struct FailingSink;

        impl AuditSink for FailingSink {
            fn record(&self, _: &AuditEvent) -> Result<(), AuditError> {
                Err(AuditError::SinkUnavailable { sink: "test" })
            }
        }

        let recorder = AuditRecorder::new(FailingSink);

        let id = ComponentId::try_from(1).unwrap();

        let event = AuditEvent::new(
            AuditSource::new(id),
            AuditSeverity::Critical,
            AuditEventKind::PolicyEvaluationFailed,
        );

        assert!(matches!(
            recorder.record(&event),
            Err(AuditError::SinkUnavailable { sink: "test" })
        ));
    }

    #[test]
    fn severity_ordering_works() {
        assert!(AuditSeverity::Critical > AuditSeverity::Error);
        assert!(AuditSeverity::Error > AuditSeverity::Warning);
        assert!(AuditSeverity::Warning > AuditSeverity::Info);
    }
}
