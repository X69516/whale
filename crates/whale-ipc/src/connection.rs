use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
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
}
