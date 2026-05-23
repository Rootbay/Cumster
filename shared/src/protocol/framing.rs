//! Length-prefixed framing for QUIC uni streams.
//!
//! Wire format per message:
//!   [4 bytes: payload length as little-endian u32] [N bytes: payload]
//!
//! This replaces the raw `write_all` / `read_to_end` pattern, providing:
//!   - Bounded reads (no 64MB OOM risk — each frame declares its size)
//!   - Streaming support (multiple frames per stream)
//!   - Future multiplexing capability

use quinn::{RecvStream, SendStream};
use anyhow::{Result, bail};

/// Maximum single frame size: 16 MB. Protects against malicious length headers.
pub const MAX_FRAME_SIZE: u32 = 16 * 1024 * 1024;

/// Write a length-prefixed frame to a QUIC send stream.
///
/// Format: [4-byte LE length][payload]
pub async fn write_frame(send: &mut SendStream, payload: &[u8]) -> Result<()> {
    let len = payload.len();
    if len > MAX_FRAME_SIZE as usize {
        bail!("Frame too large: {len} bytes (max {MAX_FRAME_SIZE})");
    }
    let len_bytes = (len as u32).to_le_bytes();
    send.write_all(&len_bytes).await?;
    send.write_all(payload).await?;
    Ok(())
}

/// Write a length-prefixed frame and finish the stream (no more data will be sent).
pub async fn write_frame_finish(send: &mut SendStream, payload: &[u8]) -> Result<()> {
    write_frame(send, payload).await?;
    send.finish()?;
    Ok(())
}

/// Read a single length-prefixed frame from a QUIC receive stream.
///
/// Returns `None` if the stream ended cleanly (peer called `finish()`).
/// Returns `Some(data)` with the frame payload.
pub async fn read_frame(recv: &mut RecvStream) -> Result<Option<Vec<u8>>> {
    // Read the 4-byte length header
    let mut len_buf = [0u8; 4];
    if !read_exact_or_eof(recv, &mut len_buf).await? {
        return Ok(None);
    }

    let len = u32::from_le_bytes(len_buf);
    if len > MAX_FRAME_SIZE {
        bail!("Frame length {len} exceeds maximum {MAX_FRAME_SIZE}");
    }

    let mut payload = vec![0u8; len as usize];
    recv.read_exact(&mut payload).await?;
    Ok(Some(payload))
}

/// Read a single frame, returning an error if the stream ends before a frame is available.
pub async fn read_frame_required(recv: &mut RecvStream) -> Result<Vec<u8>> {
    match read_frame(recv).await? {
        Some(data) => Ok(data),
        None => bail!("Expected frame but stream ended"),
    }
}

/// Helper: read exactly `buf.len()` bytes, returning false on clean EOF at the start.
async fn read_exact_or_eof(recv: &mut RecvStream, buf: &mut [u8]) -> Result<bool> {
    let mut pos = 0;
    while pos < buf.len() {
        match recv.read(&mut buf[pos..]).await? {
            Some(n) => pos += n,
            None if pos == 0 => return Ok(false),
            None => bail!("Unexpected EOF after {} of {} bytes", pos, buf.len()),
        }
    }
    Ok(true)
}
