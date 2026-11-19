#[cfg(unix)]
use tokio::net::{UnixListener, UnixStream};

#[cfg(unix)]
use crate::error::IpcResult;

#[cfg(unix)]
use std::path::Path;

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
}
