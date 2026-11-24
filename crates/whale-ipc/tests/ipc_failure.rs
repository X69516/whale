#[cfg(unix)]
mod unix_tests {
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use tokio::{
        io::{AsyncWriteExt, duplex},
        net::UnixStream,
    };
    use whale_ipc::{IpcConfig, IpcConnection, IpcError, IpcListener, PeerPolicy};

    #[tokio::test]
    async fn fails_on_truncated_frame_and_zero_length_frame() {
        let (mut client_io, server_io) = duplex(1024);
        let mut conn = IpcConnection::new(server_io, IpcConfig::default()).unwrap();

        // Zero-length prefix must be rejected immediately.
        client_io.write_all(&0u32.to_be_bytes()).await.unwrap();
        let err = conn.receive().await.unwrap_err();
        assert!(matches!(err, IpcError::InvalidFrameLength));

        // Truncated frame followed by EOF must fail cleanly.
        let (mut client_io, server_io) = duplex(1024);
        let mut conn = IpcConnection::new(server_io, IpcConfig::default()).unwrap();
        client_io.write_all(&10u32.to_be_bytes()).await.unwrap();
        client_io.write_all(b"abc").await.unwrap();
        drop(client_io);
        assert!(conn.receive().await.is_err());
    }

    #[tokio::test]
    async fn fails_with_timeout_on_stalled_ipc_peer() {
        let (_client_io, server_io) = duplex(1024);
        let config = IpcConfig {
            operation_timeout: Duration::from_millis(30),
            ..IpcConfig::default()
        };
        let mut conn = IpcConnection::new(server_io, config).unwrap();

        let err = conn.receive().await.unwrap_err();
        assert!(matches!(err, IpcError::Timeout));
    }

    #[tokio::test]
    async fn listener_rejects_unauthorized_uid_and_accepts_current_user() {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sock_path = std::env::temp_dir().join(format!("whale-ipc-auth-{suffix}.sock"));
        let _ = std::fs::remove_file(&sock_path);

        let listener = IpcListener::bind(&sock_path).await.unwrap();

        // Deny by mismatched UID.
        let client_future = UnixStream::connect(&sock_path);
        let deny_policy = PeerPolicy::allow_uids([u32::MAX]);
        let accept_future = listener.accept_authenticated(&deny_policy);
        let (client_res, accept_res) = tokio::join!(client_future, accept_future);
        assert!(client_res.is_ok());
        assert!(matches!(accept_res, Err(IpcError::UnauthorizedPeer { .. })));

        // Allow current user UID.
        let current_policy = PeerPolicy::current_user().unwrap();
        let client_future = UnixStream::connect(&sock_path);
        let accept_future = listener.accept_authenticated(&current_policy);
        let (client_res, accept_res) = tokio::join!(client_future, accept_future);
        assert!(client_res.is_ok());
        assert!(accept_res.is_ok());

        let _ = std::fs::remove_file(&sock_path);
    }
}
