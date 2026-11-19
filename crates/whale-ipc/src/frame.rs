use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::error::{IpcError, IpcResult};

pub async fn read_frame<R>(reader: &mut R, max_size: usize) -> IpcResult<Vec<u8>>
where
    R: AsyncRead + Unpin,
{
    let mut header = [0u8; 4];

    match reader.read_exact(&mut header).await {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => {
            return Err(IpcError::ConnectionClosed);
        }
        Err(error) => return Err(IpcError::Io(error)),
    }

    let length = u32::from_be_bytes(header) as usize;

    if length == 0 {
        return Err(IpcError::InvalidFrameLength);
    }

    if length > max_size {
        return Err(IpcError::FrameTooLarge);
    }

    let mut payload = vec![0u8; length];

    reader.read_exact(&mut payload).await?;

    Ok(payload)
}

pub async fn write_frame<W>(writer: &mut W, payload: &[u8], max_size: usize) -> IpcResult<()>
where
    W: AsyncWrite + Unpin,
{
    if payload.is_empty() {
        return Err(IpcError::InvalidFrameLength);
    }

    if payload.len() > max_size || payload.len() > u32::MAX as usize {
        return Err(IpcError::FrameTooLarge);
    }

    let length = (payload.len() as u32).to_be_bytes();

    writer.write_all(&length).await?;
    writer.write_all(payload).await?;
    writer.flush().await?;

    Ok(())
}
