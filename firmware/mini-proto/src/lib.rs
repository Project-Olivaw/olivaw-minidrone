//! The wire protocol between a ground station (the desktop bench app, the phone app, the
//! simulator) and the drone. `docs/protocol.md` is the reference; `fixtures/proto.json` pins the
//! bytes, written by `sim/src/mini_sim/proto.py` and asserted here, in the desktop app and in
//! the phone app.
//!
//! One frame, the same on every transport:
//!
//! ```text
//! [0]    magic 0xD8
//! [1]    frame type
//! [2..4] sequence number, u16 little-endian
//! [4..]  payload, little-endian
//! last 2 CRC-16/CCITT-FALSE of everything before, little-endian
//! ```
//!
//! Over Wi-Fi each UDP datagram carries exactly one frame. Over USB serial the frame is
//! COBS-encoded and closed by a zero byte ([`cobs`], [`stream`]), so it can share the wire with
//! the firmware's text log.
//!
//! This crate is not olivaw-drone's `drone-proto`: that one has no serial framing, no raw IMU
//! in its telemetry, and its motor test has no "propellers are off" gate.
#![no_std]

pub mod cobs;
mod crc;
mod frames;
mod replies;
pub mod stream;
mod wire;

pub use crc::crc16;
pub use frames::{
    ARM_KEY, Command, DecodeError, MAGIC, MAX_FRAME, PROPS_OFF_KEY, ParamId, decode_command, encode_command,
};
pub use replies::{
    Ack, AckCode, FLAG_BATTERY_LOW, FLAG_BATTERY_PRESENT, FLAG_GYRO_CALIBRATED, FLAG_IMU_OK,
    FLAG_LEVEL_CALIBRATED, FLAG_LINK, FLAG_PROPS_OFF, FLAG_SATURATED, Info, Param, Reason, Reply, State,
    Telemetry, decode_reply, encode_reply,
};

/// Protocol version, reported in [`Info`].
pub const PROTO_VERSION: u8 = 1;
