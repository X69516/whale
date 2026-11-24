#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

#[cfg(unix)]
pub mod auth;
pub mod config;
pub mod connection;
pub mod error;
pub mod frame;
pub mod transport;

#[cfg(unix)]
pub use auth::{PeerCredentials, PeerPolicy, authenticate_peer};
pub use config::IpcConfig;
pub use connection::IpcConnection;
pub use error::{IpcError, IpcResult};

#[cfg(unix)]
pub use transport::IpcListener;

#[cfg(all(test, unix))]
mod tests {
    use std::num::NonZeroU64;

    use tokio::net::UnixStream;
    use whale_core::ComponentId;
    use whale_protocol::{
        MessageHeader, MessageKind, MessageValidationPolicy, PROTOCOL_VERSION, ProtocolError,
        ProtocolMessage,
    };

    use super::*;

    fn message(kind: MessageKind, sender_id: u64, payload: &[u8]) -> ProtocolMessage {
        ProtocolMessage::new(
            MessageHeader::new(
                kind,
                ComponentId::new(NonZeroU64::new(sender_id).unwrap()),
                PROTOCOL_VERSION,
            ),
            payload.to_vec(),
        )
        .unwrap()
    }

    #[tokio::test]
    async fn exchanges_and_validates_protocol_messages_over_unix_stream() {
        let (client_stream, server_stream) = UnixStream::pair().unwrap();

        let policy = PeerPolicy::current_user().unwrap();
        let creds = authenticate_peer(&server_stream, &policy).unwrap();
        assert!(creds.pid.is_some());

        let mut client = IpcConnection::new(client_stream, IpcConfig::default()).unwrap();
        let mut server = IpcConnection::new(server_stream, IpcConfig::default()).unwrap();

        let outbound = message(MessageKind::Request, 1, b"status");
        client.send_message(&outbound).await.unwrap();

        let validation = MessageValidationPolicy {
            expected_sender: Some(ComponentId::new(NonZeroU64::new(1).unwrap())),
            ..MessageValidationPolicy::default()
        };
        let inbound = server.receive_message(&validation).await.unwrap();
        assert_eq!(inbound, outbound);
    }

    #[tokio::test]
    async fn rejects_unpinned_sender_over_ipc() {
        let (client_stream, server_stream) = UnixStream::pair().unwrap();

        let mut client = IpcConnection::new(client_stream, IpcConfig::default()).unwrap();
        let mut server = IpcConnection::new(server_stream, IpcConfig::default()).unwrap();

        let outbound = message(MessageKind::Request, 99, b"spoof");
        client.send_message(&outbound).await.unwrap();

        let validation = MessageValidationPolicy {
            expected_sender: Some(ComponentId::new(NonZeroU64::new(1).unwrap())),
            ..MessageValidationPolicy::default()
        };

        let err = server.receive_message(&validation).await.unwrap_err();
        assert!(matches!(
            err,
            IpcError::Protocol(ProtocolError::UnexpectedSender {
                expected: 1,
                actual: 99
            })
        ));
    }
}
