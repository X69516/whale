use crate::{error::AuditError, event::AuditEvent, sink::AuditSink};

/// Records audit events using a configured sink.
#[derive(Debug)]
pub struct AuditRecorder<S> {
    sink: S,
}

impl<S: AuditSink> AuditRecorder<S> {
    pub const fn new(sink: S) -> Self {
        Self { sink }
    }

    pub fn record(&self, event: &AuditEvent) -> Result<(), AuditError> {
        self.sink.record(event)
    }

    pub fn sink(&self) -> &S {
        &self.sink
    }
}
