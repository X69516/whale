use std::{io, time::Duration};

use tokio::{io::AsyncReadExt, net::TcpStream, sync::watch, time::timeout};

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

#[tokio::test]
async fn server_enforces_connection_limit() {
    let limits = TcpLimits {
        max_connections: 1,
        connection_timeout: Duration::from_secs(5),
        shutdown_timeout: Duration::from_millis(200),
        nodelay: true,
    };

    let server = TcpServer::bind("127.0.0.1:0", limits).await.unwrap();
    let address = server.local_addr().unwrap();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let (entered_tx, mut entered_rx) = tokio::sync::mpsc::channel::<()>(1);
    let (release_tx, release_rx) = watch::channel(false);

    let server_task = tokio::spawn(async move {
        server
            .run(shutdown_rx, move |_connection| {
                let entered_tx = entered_tx.clone();
                let mut release_rx = release_rx.clone();

                async move {
                    let _ = entered_tx.send(()).await;
                    let _ = release_rx.changed().await;
                    Ok::<(), io::Error>(())
                }
            })
            .await
    });

    let _first = TcpStream::connect(address).await.unwrap();
    timeout(Duration::from_secs(2), entered_rx.recv())
        .await
        .unwrap()
        .unwrap();

    // Second connection should be closed immediately when max_connections=1 is saturated.
    let mut second = TcpStream::connect(address).await.unwrap();
    let mut buf = [0u8; 16];
    let read = timeout(Duration::from_secs(2), second.read(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read, 0);

    let _ = release_tx.send(true);
    let _ = shutdown_tx.send(true);

    timeout(Duration::from_secs(2), server_task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn server_enforces_connection_timeout() {
    let limits = TcpLimits {
        max_connections: 4,
        connection_timeout: Duration::from_millis(50),
        shutdown_timeout: Duration::from_millis(200),
        nodelay: true,
    };

    let server = TcpServer::bind("127.0.0.1:0", limits).await.unwrap();
    let address = server.local_addr().unwrap();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let server_task = tokio::spawn(async move {
        server
            .run(shutdown_rx, |_connection| async move {
                tokio::time::sleep(Duration::from_secs(5)).await;
                Ok::<(), io::Error>(())
            })
            .await
    });

    let mut client = TcpStream::connect(address).await.unwrap();
    let mut buf = [0u8; 16];
    let read = timeout(Duration::from_secs(2), client.read(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read, 0);

    let _ = shutdown_tx.send(true);

    timeout(Duration::from_secs(2), server_task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
}
