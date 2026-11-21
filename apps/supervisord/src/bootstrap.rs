use whale_audit::{
    AuditEvent, AuditEventKind, AuditRecorder, AuditSeverity, AuditSink, AuditSource,
};
use whale_config::WhaleConfig;
use whale_core::{Component, ComponentId, LifecycleState};

#[derive(Debug)]
struct LogAuditSink;

impl AuditSink for LogAuditSink {
    fn record(&self, event: &AuditEvent) -> Result<(), whale_audit::AuditError> {
        tracing::info!(
            kind = ?event.kind(),
            severity = ?event.severity(),
            component_id = %event.source().component_id(),
            "Audit event"
        );

        Ok(())
    }
}

pub async fn run() -> anyhow::Result<()> {
    // 1. Load and validate configuration.
    let config = WhaleConfig::new();
    config.validate()?;

    let supervisor_config = &config.supervisor;

    // 2. Initialize component identity.
    let component_id = ComponentId::try_from(2_u64).map_err(anyhow::Error::msg)?;

    let mut component = Component::new(component_id, "supervisord");

    // 3. Initialize audit recorder.
    let recorder = AuditRecorder::new(LogAuditSink);
    let source = AuditSource::new(component_id);

    // 4. Start supervisor lifecycle.
    component.transition(LifecycleState::Ready)?;

    recorder.record(&AuditEvent::new(
        source,
        AuditSeverity::Info,
        AuditEventKind::ApplicationStarted,
    ))?;

    tracing::info!(
        max_workers = supervisor_config.max_workers,
        "Supervisor ready"
    );

    // 5. Wait for shutdown signal.
    crate::shutdown::wait_for_signal().await?;

    // 6. Begin graceful shutdown.
    component.transition(LifecycleState::ShuttingDown)?;

    tracing::info!("Stopping managed workers");

    // 7. Complete lifecycle.
    component.transition(LifecycleState::Stopped)?;

    recorder.record(&AuditEvent::new(
        source,
        AuditSeverity::Info,
        AuditEventKind::ApplicationStopped,
    ))?;

    Ok(())
}
