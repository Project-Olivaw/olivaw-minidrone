//! How frames reach the drone: a real serial port, UDP to the drone's access point, or a
//! simulated drone in this process.

pub mod serial;
pub mod simulated;
pub mod udp;

use mini_proto::Reply;
use mini_proto::stream::{Piece, StreamDecoder};

/// Something that arrived from the drone.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// A frame, decoded.
    Reply(Reply),
    /// A line of the firmware's text log (or anything else that was not a frame).
    Log(String),
    /// The transport broke: the port was unplugged, or could not be read.
    Closed(String),
}

/// A link to one drone.
pub trait Transport {
    /// Send one frame (not yet framed for the stream).
    fn send(&mut self, frame: &[u8]);
    /// Everything that arrived since the last call.
    fn poll(&mut self) -> Vec<Event>;
    /// What this is, for the status line.
    fn describe(&self) -> String;
    /// Telemetry frames a second the drone sends on this kind of link.
    fn telemetry_hz(&self) -> u32 {
        mini_params::SERIAL_TELEMETRY_HZ
    }
}

/// Turns the serial byte stream into events: frames are decoded, everything else is cut into
/// log lines.
#[derive(Debug, Default)]
pub struct Splitter {
    decoder: StreamDecoder,
    line: String,
}

impl Splitter {
    /// An empty splitter.
    pub fn new() -> Self {
        Self::default()
    }

    fn text(&mut self, bytes: &[u8], out: &mut Vec<Event>) {
        for ch in String::from_utf8_lossy(bytes).chars() {
            match ch {
                '\n' => {
                    let line = std::mem::take(&mut self.line);
                    let line = strip_ansi(line.trim_end_matches('\r'));
                    if !line.trim().is_empty() {
                        out.push(Event::Log(line));
                    }
                }
                c => self.line.push(c),
            }
        }
        if self.line.len() > 400 {
            out.push(Event::Log(std::mem::take(&mut self.line))); // a wall of bytes without a newline
        }
    }

    /// Feed bytes from the port; events come out in order.
    pub fn feed(&mut self, bytes: &[u8], out: &mut Vec<Event>) {
        for &byte in bytes {
            let piece = match self.decoder.push(byte) {
                Some(Piece::Frame(frame)) => Ok(mini_proto::decode_reply(frame).ok().map(|(_, reply)| reply)),
                Some(Piece::Text(text)) => Err(text.to_vec()),
                None => continue,
            };
            match piece {
                Ok(Some(reply)) => out.push(Event::Reply(reply)),
                Ok(None) => {} // a well-formed frame that is not a reply: our own command echoed back
                Err(text) => self.text(&text, out),
            }
        }
    }
}

/// Remove the colour escape sequences the firmware's logger prints.
fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use mini_proto::{Ack, AckCode, MAX_FRAME, encode_reply, stream};

    fn wire(reply: &Reply) -> Vec<u8> {
        let mut frame = [0u8; MAX_FRAME];
        let n = encode_reply(1, reply, &mut frame);
        let mut out = [0u8; 2 * MAX_FRAME];
        let m = stream::encode(&frame[..n], &mut out);
        out[..m].to_vec()
    }

    #[test]
    fn frames_and_log_lines_come_out_in_order() {
        let ack = Reply::Ack(Ack {
            command_type: 6,
            command_seq: 9,
            code: AckCode::Ok,
        });
        let mut bytes = b"\x1b[32mINFO - imu: MPU6500\x1b[0m\r\n".to_vec();
        bytes.extend(wire(&ack));
        bytes.extend(b"WARN - half a li");
        bytes.extend(wire(&ack));
        bytes.extend(b"ne\n");
        let mut s = Splitter::new();
        let mut out = Vec::new();
        // one byte at a time, as a slow port would deliver them
        for b in bytes {
            s.feed(&[b], &mut out);
        }
        assert_eq!(
            out,
            [
                Event::Log("INFO - imu: MPU6500".into()),
                Event::Reply(ack),
                Event::Reply(ack),
                Event::Log("WARN - half a line".into()),
            ]
        );
    }

    #[test]
    fn boot_noise_does_not_become_a_frame() {
        let mut s = Splitter::new();
        let mut out = Vec::new();
        s.feed(
            &[0xFF, 0x00, 0xD8, 0x81, 0x00, 0x13, 0x37, 0x00, b'o', b'k', b'\n'],
            &mut out,
        );
        assert!(out.iter().all(|e| matches!(e, Event::Log(_))), "{out:?}");
    }
}
