//! Frames on a byte stream (USB serial). The firmware's text log uses the same wire, so the
//! stream is cut at every zero byte and each piece is either a COBS frame with a good checksum
//! or text. Text is also handed out line by line, so a log line shows without waiting for the
//! next frame.

use crate::cobs;
use crate::crc::crc16;
use crate::frames::{MAGIC, MAX_FRAME};

/// Longest piece kept between two zeros. Longer runs (a boot banner) are handed out as text in parts.
pub const CHUNK: usize = 192;

/// What one closed piece of the stream turned out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece<'a> {
    /// A frame, decoded and with a valid magic and checksum (parse it with `decode_command` or `decode_reply`).
    Frame(&'a [u8]),
    /// Anything else: log text, or a damaged frame.
    Text(&'a [u8]),
}

/// Encode one frame for the stream: a zero, the COBS frame, a zero. Returns the length, or 0 if
/// `out` is too short. The leading zero closes whatever text was on the wire before it.
pub fn encode(frame: &[u8], out: &mut [u8]) -> usize {
    if out.len() < cobs::max_encoded_len(frame.len()) + 2 {
        return 0;
    }
    out[0] = 0;
    let n = cobs::encode(frame, &mut out[1..]);
    out[n + 1] = 0;
    n + 2
}

/// Splits a byte stream into frames and text.
#[derive(Debug, Clone)]
pub struct StreamDecoder {
    chunk: [u8; CHUNK],
    len: usize,
    out: [u8; CHUNK],
}

impl Default for StreamDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamDecoder {
    /// An empty decoder.
    pub const fn new() -> Self {
        Self {
            chunk: [0; CHUNK],
            len: 0,
            out: [0; CHUNK],
        }
    }

    /// Feed one byte. Returns a piece when the byte closed one.
    pub fn push(&mut self, byte: u8) -> Option<Piece<'_>> {
        if byte != 0 {
            if self.len == CHUNK {
                // a long run without a zero is text: hand it out and start again with this byte
                self.out = self.chunk;
                self.chunk[0] = byte;
                self.len = 1;
                return Some(Piece::Text(&self.out));
            }
            self.chunk[self.len] = byte;
            self.len += 1;
            // A frame's first data byte is the magic, so a piece whose second byte is anything
            // else is text: hand it out at the end of each line instead of waiting for a zero.
            if byte == b'\n' && self.len >= 2 && self.chunk[1] != MAGIC {
                let n = core::mem::take(&mut self.len);
                self.out[..n].copy_from_slice(&self.chunk[..n]);
                return Some(Piece::Text(&self.out[..n]));
            }
            return None;
        }
        let n = core::mem::take(&mut self.len);
        if n == 0 {
            return None;
        }
        match cobs::decode(&self.chunk[..n], &mut self.out) {
            Some(m) if m <= MAX_FRAME && is_frame(&self.out[..m]) => Some(Piece::Frame(&self.out[..m])),
            _ => Some(Piece::Text(&self.chunk[..n])),
        }
    }
}

fn is_frame(f: &[u8]) -> bool {
    f.len() >= 6 && f[0] == MAGIC && {
        let body = f.len() - 2;
        crc16(&f[..body]) == u16::from_le_bytes([f[body], f[body + 1]])
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec::Vec;

    use super::*;
    use crate::{Command, encode_command};

    fn feed(d: &mut StreamDecoder, bytes: &[u8]) -> Vec<(bool, Vec<u8>)> {
        let mut got = Vec::new();
        for &b in bytes {
            match d.push(b) {
                Some(Piece::Frame(f)) => got.push((true, f.to_vec())),
                Some(Piece::Text(t)) => got.push((false, t.to_vec())),
                None => {}
            }
        }
        got
    }

    #[test]
    fn frames_and_log_text_share_the_wire() {
        let mut frame = [0u8; MAX_FRAME];
        let n = encode_command(7, &Command::Stop, &mut frame);
        let mut wire = Vec::new();
        wire.extend_from_slice(b"INFO - boot\n");
        let mut enc = [0u8; 80];
        let m = encode(&frame[..n], &mut enc);
        wire.extend_from_slice(&enc[..m]);
        wire.extend_from_slice(b"WARN - x\n");
        let m = encode(&frame[..n], &mut enc);
        wire.extend_from_slice(&enc[..m]);
        let got = feed(&mut StreamDecoder::new(), &wire);
        assert_eq!(got.len(), 4);
        assert_eq!(got[0], (false, b"INFO - boot\n".to_vec()));
        assert_eq!(got[1], (true, frame[..n].to_vec()));
        assert_eq!(got[2], (false, b"WARN - x\n".to_vec()));
        assert_eq!(got[3], (true, frame[..n].to_vec()));
    }

    #[test]
    fn a_damaged_frame_is_text_and_the_next_one_still_decodes() {
        let mut frame = [0u8; MAX_FRAME];
        let n = encode_command(1, &Command::Ping, &mut frame);
        let mut enc = [0u8; 80];
        let m = encode(&frame[..n], &mut enc);
        let mut bad = enc[..m].to_vec();
        bad[3] ^= 0x10;
        let mut wire = bad;
        wire.extend_from_slice(&enc[..m]);
        let got = feed(&mut StreamDecoder::new(), &wire);
        assert_eq!(got.len(), 2);
        assert!(!got[0].0 && got[1].0);
    }

    #[test]
    fn a_log_line_comes_out_at_its_newline_without_waiting_for_a_frame() {
        let mut d = StreamDecoder::new();
        let got = feed(&mut d, b"INFO - one\nINFO - tw");
        assert_eq!(got, [(false, b"INFO - one\n".to_vec())]);
        let got = feed(&mut d, b"o\n");
        assert_eq!(got, [(false, b"INFO - two\n".to_vec())]);
        // a frame whose bytes happen to include 0x0A is not cut there
        let mut frame = [0u8; MAX_FRAME];
        let n = encode_command(0x0A0A, &Command::ThrottleCap { permille: 0x0A0A }, &mut frame);
        let mut enc = [0u8; 80];
        let m = encode(&frame[..n], &mut enc);
        assert!(enc[..m].contains(&0x0A));
        assert_eq!(feed(&mut d, &enc[..m]), [(true, frame[..n].to_vec())]);
    }

    #[test]
    fn a_long_run_without_a_zero_comes_out_as_text_in_parts() {
        let long = [b'a'; CHUNK + 10];
        let mut d = StreamDecoder::new();
        let mut got = feed(&mut d, &long);
        got.extend(feed(&mut d, &[0]));
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].1.len(), CHUNK);
        assert_eq!(got[1].1.len(), 10);
    }
}
