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

use std::io::{self, Read, Write};

/// The framing this build speaks. Raised only if frames themselves change;
/// messages are versioned by the handshake instead.
pub const FRAMING_VERSION: u16 = 1;

/// `RUMP`, [`FRAMING_VERSION`] as a little-endian `u16`, and two reserved
/// zero bytes.
pub const PREAMBLE: [u8; 8] = {
    let v = FRAMING_VERSION.to_le_bytes();
    [b'R', b'U', b'M', b'P', v[0], v[1], 0, 0]
};

/// The longest frame read or written. A length is read from the peer
/// before anything else, so this bounds what one can make the reader
/// allocate.
pub const MAX_FRAME: usize = 16 << 20;

pub fn write_preamble(w: &mut impl Write) -> io::Result<()> {
    w.write_all(&PREAMBLE)?;
    w.flush()
}

/// Reads the peer's preamble. Fails with [`io::ErrorKind::InvalidData`] if
/// it isn't [`PREAMBLE`].
pub fn read_preamble(r: &mut impl Read) -> io::Result<()> {
    let mut preamble = [0; PREAMBLE.len()];
    r.read_exact(&mut preamble)?;
    if preamble != PREAMBLE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("not a rump peer, or another framing: {preamble:02x?}"),
        ));
    }
    Ok(())
}

/// Writes `message` as one frame and flushes it.
pub fn write_frame(w: &mut impl Write, message: &[u8]) -> io::Result<()> {
    if message.len() > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("message of {} bytes is over {MAX_FRAME}", message.len()),
        ));
    }
    // Fits: MAX_FRAME is under u32::MAX.
    w.write_all(&(message.len() as u32).to_le_bytes())?;
    w.write_all(message)?;
    w.flush()
}

/// Reads the next frame's message into `buf`, replacing what it held, so a
/// connection reuses one buffer. `false` if the peer closed the stream
/// between frames. Fails if it closes partway through one, or announces
/// one over [`MAX_FRAME`].
pub fn read_frame(r: &mut impl Read, buf: &mut Vec<u8>) -> io::Result<bool> {
    let mut len = [0; 4];
    let mut got = 0;
    while got < len.len() {
        match r.read(&mut len[got..]) {
            Ok(0) if got == 0 => return Ok(false),
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => got += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    let len = u32::from_le_bytes(len) as usize;
    if len > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("frame of {len} bytes is over {MAX_FRAME}"),
        ));
    }
    buf.clear();
    buf.resize(len, 0);
    r.read_exact(buf)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn frames_read_back_in_order() {
        let mut stream = Vec::new();
        write_frame(&mut stream, b"one").unwrap();
        write_frame(&mut stream, b"").unwrap();
        write_frame(&mut stream, b"three").unwrap();

        let mut r = Cursor::new(stream);
        let mut buf = Vec::new();
        let mut frames = Vec::new();
        while read_frame(&mut r, &mut buf).unwrap() {
            frames.push(buf.clone());
        }
        assert_eq!(frames, [&b"one"[..], b"", b"three"]);
    }

    /// The length is FlatBuffers' size prefix: what `finish_size_prefixed`
    /// writes is a frame as it is.
    #[test]
    fn a_frame_is_a_size_prefixed_flatbuffer() {
        let mut b = flatbuffers::FlatBufferBuilder::new();
        let request = crate::core::wire::Request::create(
            &mut b,
            &crate::core::wire::RequestArgs::default(),
        );
        crate::core::wire::finish_size_prefixed_request_buffer(&mut b, request);
        let prefixed = b.finished_data();

        let mut framed = Vec::new();
        write_frame(&mut framed, &prefixed[4..]).unwrap();
        assert_eq!(framed, prefixed);
    }

    #[test]
    fn a_stream_cut_inside_a_frame_is_an_error() {
        let mut stream = Vec::new();
        write_frame(&mut stream, b"message").unwrap();
        for cut in [2, 6] {
            let mut r = Cursor::new(&stream[..cut]);
            let error = read_frame(&mut r, &mut Vec::new()).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof, "cut {cut}");
        }
    }

    #[test]
    fn a_length_over_the_limit_is_refused_before_reading() {
        let len = (MAX_FRAME as u32 + 1).to_le_bytes();
        let mut buf = Vec::new();
        let error = read_frame(&mut Cursor::new(len), &mut buf).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert_eq!(buf.capacity(), 0);
    }

    #[test]
    fn the_preamble_must_match() {
        let mut stream = Vec::new();
        write_preamble(&mut stream).unwrap();
        assert_eq!(&stream, b"RUMP\x01\x00\x00\x00");
        read_preamble(&mut Cursor::new(&stream)).unwrap();

        let http = b"GET / HTTP/1.1\r\n";
        let error = read_preamble(&mut Cursor::new(http)).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }
}
