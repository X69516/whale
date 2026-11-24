use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
};
use whale_protocol::{
    MessageValidationPolicy, PROTOCOL_VERSION, ProtocolMessage, decode_body, encode_body,
};

use crate::{
    config::IpcConfig,
    error::{IpcError, IpcResult},
    frame::{read_frame, write_frame},
};

#[derive(Debug)]
pub struct IpcConnection<S> {
    stream: S,
    config: IpcConfig,
}

impl<S> IpcConnection<S>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    pub fn new(stream: S, config: IpcConfig) -> IpcResult<Self> {
        config.validate()?;

        Ok(Self { stream, config })
    }

    pub async fn receive(&mut self) -> IpcResult<Vec<u8>> {
        match timeout(
            self.config.operation_timeout,
            read_frame(&mut self.stream, self.config.max_frame_size),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => Err(IpcError::Timeout),
        }
    }

    pub async fn send(&mut self, payload: &[u8]) -> IpcResult<()> {
        match timeout(
            self.config.operation_timeout,
            write_frame(&mut self.stream, payload, self.config.max_frame_size),
        )
        .await
        {
            Ok(result) => result,
            Err(_) => Err(IpcError::Timeout),
        }
    }

    /// Validates, encodes, and sends a [`ProtocolMessage`] over this IPC connection.
    pub async fn send_message(&mut self, message: &ProtocolMessage) -> IpcResult<()> {
        message.validate(PROTOCOL_VERSION)?;
        let encoded = encode_body(message)?;
        self.send(&encoded).await
    }

    /// Receives a frame, decodes it into a [`ProtocolMessage`], and validates it
    /// against `policy`.
    pub async fn receive_message(
        &mut self,
        policy: &MessageValidationPolicy,
    ) -> IpcResult<ProtocolMessage> {
        let frame = self.receive().await?;
        let message = decode_body(&frame, policy.supported_version)?;
        policy.validate(&message)?;
        Ok(message)
    }
}
