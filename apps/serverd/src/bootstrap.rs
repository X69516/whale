use std::time::Duration;

use tokio::sync::watch;
use whale_config::WhaleConfig;
use whale_core::{Component, ComponentId, LifecycleState};
use whale_tcp::{TcpLimits, TcpServer};

pub async fn run(config: WhaleConfig) -> anyhow::Result<()> {
    config.validate()?;

    let server_config = &config.server;

    // 1. Initialize the server component.
    let component_id = ComponentId::try_from(1_u64).map_err(anyhow::Error::msg)?;

    let mut component = Component::new(component_id, "serverd");

    // 2. Build TCP limits.
    let limits = TcpLimits {
        max_connections: server_config.max_connections,
        connection_timeout: server_config.connection_timeout,
        shutdown_timeout: server_config.shutdown_timeout,
        ..TcpLimits::default()
    };

    // 3. Bind TCP listener.
    let server = TcpServer::bind(&server_config.listen_addr, limits).await?;

    component.transition(LifecycleState::Ready)?;
    component.transition(LifecycleState::Running)?;

    tracing::info!(
        address = %server_config.listen_addr,
        max_connections = server_config.max_connections,
        "Whale server started"
    );

    // 5. Initialize graceful shutdown.
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let mut server_task = tokio::spawn(async move {
        server
            .run(shutdown_rx, |connection| async move {
                // HTTP processing will be implemented in whale-http.
                drop(connection);
                Ok(())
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
