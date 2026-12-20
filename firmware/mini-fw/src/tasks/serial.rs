//! The bench link over USB serial (`docs/protocol.md`, "Serial"): the same frames as UDP, each
//! COBS-encoded between two zero bytes, on the wire the log text also uses.
//!
//! Receiving: UART0's receiver, cut at every zero. Sending: through `esp-println`'s printer,
//! the one writer on GPIO1, so a frame and a log line never interleave. Nothing is sent until a
//! valid frame arrives, and telemetry stops `SESSION_TIMEOUT_MS` after the last one: a serial
//! monitor without the desktop app shows plain log text.

use embassy_futures::select::{Either, select};
use embassy_time::{Duration, Ticker};
use esp_println::Printer;
use mini_board::serial::SerialRx;
use mini_proto::stream::{self, Piece, StreamDecoder};
use mini_proto::{MAX_FRAME, Reply, encode_reply};

use crate::shared::{SharedCore, note_serial_frame, now_ms, serial_active, with_core};

const WIRE: usize = MAX_FRAME + 4;

fn send(frame: &[u8]) {
    let mut wire = [0u8; WIRE];
    let n = stream::encode(frame, &mut wire);
    Printer::write_bytes(&wire[..n]);
}

/// The serial link task.
#[embassy_executor::task]
pub async fn run(core: &'static SharedCore, mut rx: SerialRx) {
    let mut decoder = StreamDecoder::new();
    let mut telemetry = Ticker::every(Duration::from_hz(u64::from(mini_params::SERIAL_TELEMETRY_HZ)));
    let mut buf = [0u8; 64];
    let mut reply = [0u8; MAX_FRAME];
    log::info!(
        "serial: bench link ready on USB at {} baud",
        mini_params::SERIAL_BAUD
    );
    loop {
        match select(rx.read_async(&mut buf), telemetry.next()).await {
            Either::First(Ok(n)) => {
                for &byte in &buf[..n] {
                    let Some(Piece::Frame(frame)) = decoder.push(byte) else {
                        continue; // text, noise or half a frame: not ours
                    };
                    let (len, valid) = with_core(core, |c| {
                        let bad = c.bad_frames();
                        let len = c.handle_frame(now_ms(), frame, &mut reply);
                        (len, c.bad_frames() == bad)
                    });
                    if valid {
                        note_serial_frame();
                    }
                    if len > 0 {
                        send(&reply[..len]);
                    }
                }
            }
            Either::First(Err(_)) => {} // an overrun or a framing error: the stream resynchronises at the next zero
            Either::Second(()) => {
                if !serial_active() {
                    continue;
                }
                let len = with_core(core, |c| c.poll_reply(&mut reply));
                if len > 0 {
                    send(&reply[..len]);
                }
                let len = with_core(core, |c| {
                    let seq = c.telemetry_seq();
                    encode_reply(seq, &Reply::Telemetry(c.telemetry()), &mut reply)
                });
                send(&reply[..len]);
                let len = with_core(core, |c| {
                    let seq = c.telemetry_seq();
                    encode_reply(seq, &Reply::Status(c.status()), &mut reply)
                });
                send(&reply[..len]);
            }
        }
    }
}
