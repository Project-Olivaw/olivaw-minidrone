//! Byte-level helpers shared by commands and replies: a bounds-checked writer and reader.

use crate::crc::crc16;
use crate::frames::{DecodeError, MAGIC, MAX_FRAME};

/// Writes a frame into a caller's buffer without ever indexing past its end.
pub(crate) struct Writer<'a> {
    buf: &'a mut [u8],
    n: usize,
}

impl<'a> Writer<'a> {
    /// Start a frame: magic, type, sequence number.
    pub(crate) fn start(buf: &'a mut [u8], frame_type: u8, seq: u16) -> Self {
        let mut w = Self { buf, n: 0 };
        w.u8(MAGIC);
        w.u8(frame_type);
        w.u16(seq);
        w
    }

    pub(crate) fn u8(&mut self, v: u8) {
        if let Some(slot) = self.buf.get_mut(self.n) {
            *slot = v;
        }
        self.n += 1;
    }

    pub(crate) fn u16(&mut self, v: u16) {
        for b in v.to_le_bytes() {
            self.u8(b);
        }
    }

    pub(crate) fn i16(&mut self, v: i16) {
        self.u16(v as u16);
    }

    pub(crate) fn u32(&mut self, v: u32) {
        for b in v.to_le_bytes() {
            self.u8(b);
        }
    }

    pub(crate) fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }

    /// Append the checksum; the frame length, or 0 if the buffer was too short.
    pub(crate) fn finish(mut self) -> usize {
        if self.n + 2 > self.buf.len() {
            return 0;
        }
        let crc = crc16(&self.buf[..self.n]);
        self.u16(crc);
        self.n
    }
}

/// Reads a payload whose length was already checked.
pub(crate) struct Reader<'a> {
    p: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    pub(crate) const fn new(p: &'a [u8]) -> Self {
        Self { p, i: 0 }
    }

    pub(crate) fn u8(&mut self) -> u8 {
        let v = self.p.get(self.i).copied().unwrap_or(0);
        self.i += 1;
        v
    }

    pub(crate) fn u16(&mut self) -> u16 {
        let lo = self.u8();
        let hi = self.u8();
        u16::from_le_bytes([lo, hi])
    }

    pub(crate) fn i16(&mut self) -> i16 {
        self.u16() as i16
    }

    pub(crate) fn u32(&mut self) -> u32 {
        let lo = self.u16();
        let hi = self.u16();
        u32::from(lo) | (u32::from(hi) << 16)
    }

    pub(crate) fn f32(&mut self) -> f32 {
        f32::from_bits(self.u32())
    }

    pub(crate) fn i16x3(&mut self) -> [i16; 3] {
        [self.i16(), self.i16(), self.i16()]
    }
}

/// Check the header and the checksum: `(type, seq, payload)`.
pub(crate) fn open(frame: &[u8]) -> Result<(u8, u16, &[u8]), DecodeError> {
    if frame.len() < 6 || frame.len() > MAX_FRAME {
        return Err(DecodeError::Length);
    }
    if frame[0] != MAGIC {
        return Err(DecodeError::Magic);
    }
    let body = frame.len() - 2;
    let crc = u16::from_le_bytes([frame[body], frame[body + 1]]);
    if crc16(&frame[..body]) != crc {
        return Err(DecodeError::Crc);
    }
    Ok((
        frame[1],
        u16::from_le_bytes([frame[2], frame[3]]),
        &frame[4..body],
    ))
}

/// Fail unless the payload has exactly the length its type demands.
pub(crate) fn expect_len(payload: &[u8], len: usize) -> Result<(), DecodeError> {
    if payload.len() == len {
        Ok(())
    } else {
        Err(DecodeError::Length)
    }
}
