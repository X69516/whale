use std::{collections::VecDeque, io};

use tokio::{io::AsyncReadExt, net::TcpStream};

use whale_protocol::{FrameDecoder, ProtocolError, ProtocolMessage};

#[derive(Debug)]
pub struct TcpConnection {
    stream: TcpStream,
    peer: std::net::SocketAddr,
    pending: VecDeque<ProtocolMessage>,
}

impl TcpConnection {
    pub(crate) fn new(stream: TcpStream, peer: std::net::SocketAddr) -> Self {
        Self {
            stream,
            peer,
            pending: VecDeque::new(),
        }
    }

    pub fn peer_addr(&self) -> std::net::SocketAddr {
        self.peer
    }

    /// Returns a mutable reference to the underlying TCP stream.
    pub fn stream_mut(&mut self) -> &mut TcpStream {
        &mut self.stream
    }

    /// Consumes the wrapper and returns the underlying TCP stream.
    pub fn into_stream(self) -> TcpStream {
        self.stream
    }

    pub async fn read_message(
        &mut self,
        decoder: &mut FrameDecoder,
    ) -> Result<ProtocolMessage, ConnectionError> {
        if let Some(message) = self.pending.pop_front() {
            return Ok(message);
        }

        let mut buffer = [0u8; 4096];

        loop {
            let read = self.stream.read(&mut buffer).await?;

            if read == 0 {
                return Err(ConnectionError::Closed);
            }

            let messages = decoder
                .feed(&buffer[..read])
                .map_err(ConnectionError::Protocol)?;

            self.pending.extend(messages);

            if let Some(message) = self.pending.pop_front() {
                return Ok(message);
            }
        }
    }
}

#[derive(Debug)]
pub enum ConnectionError {
    Io(io::Error),
    Protocol(ProtocolError),
    Closed,
}

impl std::fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "TCP I/O error: {error}"),
            Self::Protocol(error) => write!(f, "protocol error: {error}"),
            Self::Closed => write!(f, "connection closed"),
        }
    }
}

impl std::error::Error for ConnectionError {}

impl From<io::Error> for ConnectionError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
