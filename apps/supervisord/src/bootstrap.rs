use whale_audit::{
    AuditEvent, AuditEventKind, AuditRecorder, AuditSeverity, AuditSink, AuditSource,
};
use whale_config::WhaleConfig;
use whale_core::{Component, ComponentId, LifecycleState};
use whale_sandbox::{ProcessIsolationStatus, SandboxProfile, verify_isolation};
use whale_supervisor::WorkerSupervisor;
use whale_worker::{ResourceBudget, WorkerId, WorkerRole, WorkerSpec};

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

pub async fn run(config: WhaleConfig) -> anyhow::Result<()> {
    config.validate()?;

    let supervisor_config = &config.supervisor;

    // 1. Initialize component identity.
    let component_id = ComponentId::try_from(2_u64).map_err(anyhow::Error::msg)?;

    let mut component = Component::new(component_id, "supervisord");

    // 2. Initialize audit recorder.
    let recorder = AuditRecorder::new(LogAuditSink);
    let source = AuditSource::new(component_id);

    // 3. Initialize worker supervisor.
    let mut supervisor = WorkerSupervisor::new(supervisor_config.clone())?;
    let worker_id = WorkerId::try_from(1_u64).map_err(anyhow::Error::msg)?;
    let worker_spec = WorkerSpec::new(
        worker_id,
        "http-worker-1",
        WorkerRole::Http,
        ResourceBudget::default(),
    )?;
    supervisor.register(worker_spec)?;
    supervisor.mark_ready(worker_id)?;
    supervisor.start(worker_id)?;

    // 4. Start supervisor lifecycle.
    component.transition(LifecycleState::Ready)?;
    component.transition(LifecycleState::Running)?;

    recorder.record(&AuditEvent::new(
        source,
        AuditSeverity::Info,
        AuditEventKind::ApplicationStarted,
    ))?;

    tracing::info!(
        max_workers = supervisor_config.max_workers,
        active_workers = supervisor.len(),
        "Supervisor ready"
    );

    #[cfg(target_os = "linux")]
    {
        let expected_profile = SandboxProfile::default();
        if let Ok(status) = ProcessIsolationStatus::read_current() {
            let report = verify_isolation(&expected_profile, &status);
            tracing::info!(
                compliant = report.compliant,
                violations = ?report.violations,
                "Checked current process sandbox isolation status"
            );
        }
    }

    // 5. Wait for shutdown signal.
    crate::shutdown::wait_for_signal().await?;

    // 6. Begin graceful shutdown.
    component.transition(LifecycleState::ShuttingDown)?;

    let stopped_workers = supervisor.shutdown_all()?;
    tracing::info!(stopped_workers, "Stopped managed workers");

    // 7. Complete lifecycle.
    component.transition(LifecycleState::Stopped)?;

    recorder.record(&AuditEvent::new(
        source,
        AuditSeverity::Info,
        AuditEventKind::ApplicationStopped,
    ))?;

    Ok(())
}
