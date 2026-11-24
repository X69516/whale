use std::{path::PathBuf, sync::Arc, time::Duration};

use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::watch,
};
use whale_audit::{AuditError, AuditEvent, AuditRecorder, AuditSink, AuditSource};
use whale_config::WhaleConfig;
use whale_core::{Component, ComponentId, LifecycleState};
use whale_http::{
    HttpError, HttpLimits, HttpResponse, Method, StatusCode, read_request, write_response,
};
use whale_identity::{CredentialKind, CredentialMetadata, Subject};
use whale_policy::{Action, Effect, PolicyEngine, PolicyRule, ResourceMatcher, SubjectMatcher};
use whale_router::{
    Capability, CapabilitySet, RequestContext, Route, RouteMatcher, RouteOutcome, Router,
};
use whale_tcp::{TcpLimits, TcpServer};
use whale_tls::{TlsAcceptor, TlsConfig};

#[derive(Debug)]
struct TracingAuditSink;

impl AuditSink for TracingAuditSink {
    fn record(&self, event: &AuditEvent) -> Result<(), AuditError> {
        tracing::info!(
            kind = ?event.kind(),
            severity = ?event.severity(),
            component_id = %event.source().component_id(),
            "Security audit decision"
        );
        Ok(())
    }
}

fn build_router_and_policy() -> anyhow::Result<(Router, PolicyEngine)> {
    let mut router = Router::new();
    router.register(Route::new(
        "root-get",
        Method::Get,
        RouteMatcher::Exact("/".to_string()),
        Action::Read,
        Capability::PublicRead,
    )?)?;
    router.register(Route::new(
        "root-head",
        Method::Head,
        RouteMatcher::Exact("/".to_string()),
        Action::Read,
        Capability::PublicRead,
    )?)?;
    router.register(Route::new(
        "health-get",
        Method::Get,
        RouteMatcher::Exact("/health".to_string()),
        Action::Read,
        Capability::HealthRead,
    )?)?;
    router.register(Route::new(
        "health-head",
        Method::Head,
        RouteMatcher::Exact("/health".to_string()),
        Action::Read,
        Capability::HealthRead,
    )?)?;
    router.register(
        Route::new(
            "admin",
            Method::Get,
            RouteMatcher::Prefix("/admin".to_string()),
            Action::Manage,
            Capability::AdminManage,
        )?
        .requiring_authentication(),
    )?;

    let mut policy = PolicyEngine::new();
    policy.add_rule(PolicyRule::new(
        "allow-public-root",
        Effect::Allow,
        SubjectMatcher::Any,
        Action::Read,
        ResourceMatcher::Exact("/".to_string()),
    )?)?;
    policy.add_rule(PolicyRule::new(
        "allow-public-health",
        Effect::Allow,
        SubjectMatcher::Any,
        Action::Read,
        ResourceMatcher::Exact("/health".to_string()),
    )?)?;

    Ok((router, policy))
}

async fn handle_http_stream<S, A>(
    mut stream: S,
    http_limits: &HttpLimits,
    router: &Router,
    policy: &PolicyEngine,
    audit: &AuditRecorder<A>,
    audit_source: AuditSource,
) where
    S: AsyncRead + AsyncWrite + Unpin,
    A: AuditSink,
{
    let response = match read_request(&mut stream, http_limits).await {
        Ok(request) => {
            let capabilities = CapabilitySet::public_defaults();
            let ctx = RequestContext::new(
                &Subject::Anonymous,
                CredentialMetadata::new(CredentialKind::None),
                &capabilities,
            );

            match router.authorize(&request, &ctx, policy, audit, audit_source) {
                RouteOutcome::Allowed { route_id, .. } => {
                    match (request.method, route_id.as_str()) {
                        (Method::Head, _) => HttpResponse::new(StatusCode::OK),
                        (_, "health-get") => HttpResponse::text(StatusCode::OK, b"ok\n".to_vec()),
                        _ => HttpResponse::text(StatusCode::OK, b"whale\n".to_vec()),
                    }
                }
                RouteOutcome::Denied { status, reason, .. } => {
                    if request.method == Method::Head {
                        HttpResponse::new(status)
                    } else {
                        HttpResponse::text(status, format!("{reason}\n").into_bytes())
                    }
                }
                RouteOutcome::NotFound => {
                    if request.method == Method::Head {
                        HttpResponse::new(StatusCode::NOT_FOUND)
                    } else {
                        HttpResponse::text(StatusCode::NOT_FOUND, b"not found\n".to_vec())
                    }
                }
            }
        }
        Err(HttpError::ConnectionClosed) => return,
        Err(error) => {
            tracing::debug!(error = %error, "Rejected malformed or limited HTTP request");
            HttpResponse::text(
                error.status_code(),
                format!("{}\n", error.status_code()).into_bytes(),
            )
        }
    };

    if let Err(error) = write_response(&mut stream, &response).await {
        tracing::debug!(error = %error, "Failed to write HTTP response");
    }
}

pub async fn run(config: WhaleConfig) -> anyhow::Result<()> {
    config.validate()?;

    let server_config = &config.server;

    // 1. Initialize the server component.
    let component_id = ComponentId::try_from(1_u64).map_err(anyhow::Error::msg)?;
    let mut component = Component::new(component_id, "serverd");

    // 2. Build Zero Trust router, default-deny policy engine, and audit recorder.
    let (router, policy) = build_router_and_policy()?;
    let router = Arc::new(router);
    let policy = Arc::new(policy);
    let audit = Arc::new(AuditRecorder::new(TracingAuditSink));
    let audit_source = AuditSource::new(component_id);

    // 3. Configure optional TLS acceptor.
    let tls_acceptor = match (&server_config.tls_cert_path, &server_config.tls_key_path) {
        (Some(cert), Some(key)) => {
            let tls_config = TlsConfig {
                cert_path: PathBuf::from(cert),
                key_path: PathBuf::from(key),
                handshake_timeout: server_config.connection_timeout,
                ..TlsConfig::default()
            };
            Some(Arc::new(TlsAcceptor::from_config(&tls_config)?))
        }
        _ => None,
    };

    // 4. Build TCP limits and bind TCP listener.
    let limits = TcpLimits {
        max_connections: server_config.max_connections,
        connection_timeout: server_config.connection_timeout,
        shutdown_timeout: server_config.shutdown_timeout,
        ..TcpLimits::default()
    };

    let server = TcpServer::bind(&server_config.listen_addr, limits).await?;

    component.transition(LifecycleState::Ready)?;
    component.transition(LifecycleState::Running)?;

    tracing::info!(
        address = %server_config.listen_addr,
        max_connections = server_config.max_connections,
        tls_enabled = tls_acceptor.is_some(),
        routes = router.len(),
        "Whale server started"
    );

    // 5. Initialize graceful shutdown.
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let http_limits = HttpLimits {
        request_timeout: server_config.connection_timeout,
        ..HttpLimits::default()
    };

    let mut server_task = tokio::spawn(async move {
        server
            .run(shutdown_rx, move |connection| {
                let http_limits = http_limits.clone();
                let router = Arc::clone(&router);
                let policy = Arc::clone(&policy);
                let audit = Arc::clone(&audit);
                let tls_acceptor = tls_acceptor.clone();

                async move {
                    let stream = connection.into_stream();

                    if let Some(acceptor) = tls_acceptor {
                        match acceptor.accept(stream).await {
                            Ok(tls_stream) => {
                                handle_http_stream(
                                    tls_stream,
                                    &http_limits,
                                    &router,
                                    &policy,
                                    &audit,
                                    audit_source,
                                )
                                .await;
                            }
                            Err(error) => {
                                tracing::debug!(error = %error, "TLS handshake failed");
                            }
                        }
                    } else {
                        handle_http_stream(
                            stream,
                            &http_limits,
                            &router,
                            &policy,
                            &audit,
                            audit_source,
                        )
                        .await;
                    }

                    Ok(())
                }
            })
            .await
    });

    // 6. Wait for shutdown signal or server termination.
    tokio::select! {
        result = &mut server_task => {
            result??;
        }

        _ = crate::shutdown::wait_for_signal() => {
            tracing::info!("Shutdown requested");

            let _ = shutdown_tx.send(true);

            tokio::select! {
                result = &mut server_task => {
                    result??;
                }

                _ = tokio::time::sleep(
                    server_config.shutdown_timeout + Duration::from_secs(1)
                ) => {
                    tracing::warn!("Shutdown timed out");

                    server_task.abort();
                    let _ = server_task.await;
                }
            }
        }
    }

    // 7. Complete component lifecycle.
    component.transition(LifecycleState::ShuttingDown)?;
    component.transition(LifecycleState::Stopped)?;

    tracing::info!("Whale server stopped");

    Ok(())
}
