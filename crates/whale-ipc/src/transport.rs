#[cfg(unix)]
use std::path::Path;

#[cfg(unix)]
use tokio::net::{UnixListener, UnixStream};

#[cfg(unix)]
use crate::{
    auth::{PeerCredentials, PeerPolicy, authenticate_peer},
    error::IpcResult,
};

#[cfg(unix)]
#[derive(Debug)]
pub struct IpcListener {
    listener: UnixListener,
}

#[cfg(unix)]
impl IpcListener {
    pub async fn bind(path: impl AsRef<Path>) -> IpcResult<Self> {
        let listener = UnixListener::bind(path)?;

        Ok(Self { listener })
    }

    pub async fn accept(&self) -> IpcResult<UnixStream> {
        let (stream, _) = self.listener.accept().await?;

        Ok(stream)
    }

    /// Accepts an incoming Unix socket connection and verifies its OS peer credentials
    /// against `policy` before returning the stream.
    pub async fn accept_authenticated(
        &self,
        policy: &PeerPolicy,
    ) -> IpcResult<(UnixStream, PeerCredentials)> {
        let stream = self.accept().await?;
        let credentials = authenticate_peer(&stream, policy)?;

        Ok((stream, credentials))
    }
}
