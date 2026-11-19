use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use tokio::{net::TcpStream, sync::watch, time::timeout};

use whale_tcp::{TcpLimits, TcpServer};

#[tokio::test]
async fn server_handles_multiple_connections() {
    let server = TcpServer::bind("127.0.0.1:0", TcpLimits::default())
        .await
        .unwrap();

    let address = server.local_addr().unwrap();

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let accepted = Arc::new(AtomicUsize::new(0));

    let server_task = tokio::spawn({
        let accepted = Arc::clone(&accepted);

        async move {
            server
                .run(shutdown_rx, move |_connection| {
                    accepted.fetch_add(1, Ordering::SeqCst);

                    async { Ok::<(), io::Error>(()) }
                })
                .await
        }
    });

    let first = TcpStream::connect(address).await.unwrap();
    let second = TcpStream::connect(address).await.unwrap();

    timeout(Duration::from_secs(2), async {
        loop {
            if accepted.load(Ordering::SeqCst) >= 2 {
                break;
            }

            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("server did not accept both connections");

    drop(first);
    drop(second);

    shutdown_tx.send(true).unwrap();

    timeout(Duration::from_secs(2), server_task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();

    assert_eq!(accepted.load(Ordering::SeqCst), 2);
}
