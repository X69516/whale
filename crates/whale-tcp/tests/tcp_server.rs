use std::{io, time::Duration};

use tokio::{net::TcpStream, sync::watch, time::timeout};

use whale_tcp::{TcpLimits, TcpServer};

#[tokio::test]
async fn server_accepts_connection() {
    let server = TcpServer::bind("127.0.0.1:0", TcpLimits::default())
        .await
        .unwrap();

    let address = server.local_addr().unwrap();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server_task = tokio::spawn(async move {
        server
            .run(
                shutdown_rx,
                |_connection| async move { Ok::<(), io::Error>(()) },
            )
            .await
    });

    let client = TcpStream::connect(address).await.unwrap();
    drop(client);

    shutdown_tx.send(true).unwrap();

    timeout(Duration::from_secs(2), server_task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn server_shuts_down_gracefully() {
    let server = TcpServer::bind("127.0.0.1:0", TcpLimits::default())
        .await
        .unwrap();

    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server_task = tokio::spawn(async move {
        server
            .run(
                shutdown_rx,
                |_connection| async move { Ok::<(), io::Error>(()) },
            )
            .await
    });

    shutdown_tx.send(true).unwrap();

    timeout(Duration::from_secs(2), server_task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}
