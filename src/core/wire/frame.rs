//! Messages on a byte stream. TCP delivers bytes, not messages, so each
//! message is a frame: its length as a little-endian `u32`, then its bytes.
//! That's a FlatBuffers size-prefixed buffer, so a client in any language
//! can write one with its library's `FinishSizePrefixed`.
//!
//! A connection opens with [`PREAMBLE`] from the client, which the server
//! echoes or hangs up. It versions the framing, which can't be versioned
//! inside a frame, and fails a peer speaking another protocol at once
//! rather than reading its first bytes as a length. Then the client sends
//! `Hello` and the server answers `Welcome`; see
//! [`handshake`](super::handshake).
//!
//! The functions are async, on any tokio stream. Each write flushes, so
//! give them a buffered stream (`BufStream`) to send a frame as one write.

use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// The framing this build speaks. Raised only if frames themselves change;
/// messages are versioned by the handshake instead.
pub const FRAMING_VERSION: u16 = 1;

/// `RUMP`, [`FRAMING_VERSION`] as a little-endian `u16`, and two reserved
/// zero bytes.
pub const PREAMBLE: [u8; 8] = {
    let v = FRAMING_VERSION.to_le_bytes();
    [b'R', b'U', b'M', b'P', v[0], v[1], 0, 0]
};

/// The longest frame written, and the default for the longest read. A
/// reader can lower it, e.g. the server with `--max-frame`.
pub const MAX_FRAME: usize = 16 << 20;

/// The most [`read_frame`] reserves before a frame's bytes arrive. Past it,
/// the buffer grows with the bytes received, so a peer that announces a
/// long frame and sends little of it costs little.
const RESERVE: usize = 64 << 10;

pub async fn write_preamble(
    w: &mut (impl AsyncWrite + Unpin),
) -> io::Result<()> {
    w.write_all(&PREAMBLE).await?;
    w.flush().await
}

/// Reads the peer's preamble. Fails with [`io::ErrorKind::InvalidData`] if
/// it isn't [`PREAMBLE`].
pub async fn read_preamble(r: &mut (impl AsyncRead + Unpin)) -> io::Result<()> {
    let mut preamble = [0; PREAMBLE.len()];
    r.read_exact(&mut preamble).await?;
    if preamble != PREAMBLE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("not a rump peer, or another framing: {preamble:02x?}"),
        ));
    }
    Ok(())
}

/// Writes `message` as one frame and flushes it.
pub async fn write_frame(
    w: &mut (impl AsyncWrite + Unpin),
    message: &[u8],
) -> io::Result<()> {
    if message.len() > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("message of {} bytes is over {MAX_FRAME}", message.len()),
        ));
    }
    // Fits: MAX_FRAME is under u32::MAX.
    w.write_all(&(message.len() as u32).to_le_bytes()).await?;
    w.write_all(message).await?;
    w.flush().await
}

/// Reads the next frame's message into `buf`, replacing what it held, so a
/// connection reuses one buffer. `false` if the peer closed the stream between
/// frames. Fails if it closes partway through one, or announces one over
/// `max` bytes.
pub async fn read_frame(
    r: &mut (impl AsyncRead + Unpin),
    buf: &mut Vec<u8>,
    max: usize,
) -> io::Result<bool> {
    let mut len = [0; 4];
    let mut got = 0;
    while got < len.len() {
        match r.read(&mut len[got..]).await? {
            0 if got == 0 => return Ok(false),
            0 => return Err(io::ErrorKind::UnexpectedEof.into()),
            n => got += n,
        }
    }
    let len = u32::from_le_bytes(len) as usize;
    if len > max {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("frame of {len} bytes is over {max}"),
        ));
    }
    buf.clear();
    // Grows with the bytes as they arrive, not to the length announced.
    buf.reserve(len.min(RESERVE));
    if (&mut *r).take(len as u64).read_to_end(buf).await? < len {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn frames_read_back_in_order() {
        let mut stream = Vec::new();
        write_frame(&mut stream, b"one").await.unwrap();
        write_frame(&mut stream, b"").await.unwrap();
        write_frame(&mut stream, b"three").await.unwrap();

        let mut r = &stream[..];
        let mut buf = Vec::new();
        let mut frames = Vec::new();
        while read_frame(&mut r, &mut buf, MAX_FRAME).await.unwrap() {
            frames.push(buf.clone());
        }
        assert_eq!(frames, [&b"one"[..], b"", b"three"]);
    }

    /// The length is FlatBuffers' size prefix: what `finish_size_prefixed`
    /// writes is a frame as it is.
    #[tokio::test]
    async fn a_frame_is_a_size_prefixed_flatbuffer() {
        let mut b = flatbuffers::FlatBufferBuilder::new();
        let request = crate::core::wire::Request::create(
            &mut b,
            &crate::core::wire::RequestArgs::default(),
        );
        crate::core::wire::finish_size_prefixed_request_buffer(&mut b, request);
        let prefixed = b.finished_data();

        let mut framed = Vec::new();
        write_frame(&mut framed, &prefixed[4..]).await.unwrap();
        assert_eq!(framed, prefixed);
    }

    #[tokio::test]
    async fn a_stream_cut_inside_a_frame_is_an_error() {
        let mut stream = Vec::new();
        write_frame(&mut stream, b"message").await.unwrap();
        for cut in [2, 6] {
            let mut r = &stream[..cut];
            let error = read_frame(&mut r, &mut Vec::new(), MAX_FRAME)
                .await
                .unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof, "cut {cut}");
        }
    }

    #[tokio::test]
    async fn a_length_over_the_limit_is_refused_before_reading() {
        let len = (MAX_FRAME as u32 + 1).to_le_bytes();
        let mut buf = Vec::new();
        let error = read_frame(&mut &len[..], &mut buf, MAX_FRAME)
            .await
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(buf.capacity(), 0);
    }

    #[tokio::test]
    async fn a_lower_limit_refuses_a_frame_under_max_frame() {
        let mut stream = Vec::new();
        write_frame(&mut stream, b"message").await.unwrap();
        let mut r = &stream[..];
        let error = read_frame(&mut r, &mut Vec::new(), 6).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);

        let mut buf = Vec::new();
        assert!(read_frame(&mut &stream[..], &mut buf, 7).await.unwrap());
        assert_eq!(buf, b"message");
    }

    /// A peer announcing a long frame and sending little of it makes the
    /// reader allocate what it sent, not what it announced.
    #[tokio::test]
    async fn a_frame_is_allocated_as_its_bytes_arrive() {
        let mut stream = (1u32 << 20).to_le_bytes().to_vec();
        stream.extend_from_slice(&[7; 10]);
        let mut buf = Vec::new();
        let error = read_frame(&mut &stream[..], &mut buf, MAX_FRAME)
            .await
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
        assert!(buf.capacity() <= RESERVE, "{}", buf.capacity());
    }

    #[tokio::test]
    async fn the_preamble_must_match() {
        let mut stream = Vec::new();
        write_preamble(&mut stream).await.unwrap();
        assert_eq!(&stream, b"RUMP\x01\x00\x00\x00");
        read_preamble(&mut &stream[..]).await.unwrap();

        let http = b"GET / HTTP/1.1\r\n";
        let error = read_preamble(&mut &http[..]).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
