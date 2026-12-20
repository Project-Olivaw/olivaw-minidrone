//! Drone to ground station: telemetry, acknowledgements, information and parameter values.

use crate::codes::{AckCode, Reason, State};
use crate::frames::DecodeError;
use crate::param_id::ParamId;
use crate::wire::{Reader, Writer, expect_len, open};

const T_TELEMETRY: u8 = 0x81;
const T_ACK: u8 = 0x82;
const T_INFO: u8 = 0x83;
const T_PARAM: u8 = 0x84;
const T_TOKEN: u8 = 0x85;
const T_STATUS: u8 = 0x86;

/// [`Status::test_motor`] when no motor test is running.
pub const NO_MOTOR: u8 = 0xFF;

/// Telemetry flag: the mixer had to scale a demand.
pub const FLAG_SATURATED: u8 = 1 << 0;
/// Telemetry flag: setpoints are arriving.
pub const FLAG_LINK: u8 = 1 << 1;
/// Telemetry flag: the IMU answers.
pub const FLAG_IMU_OK: u8 = 1 << 2;
/// Telemetry flag: the battery is under the low threshold.
pub const FLAG_BATTERY_LOW: u8 = 1 << 3;
/// Telemetry flag: SOME ground station holds a propellers-off token. It does not say that
/// yours does: only the [`Token`] you were given lets you run a motor test.
pub const FLAG_PROPS_OFF: u8 = 1 << 4;
/// Telemetry flag: the gyro bias is known.
pub const FLAG_GYRO_CALIBRATED: u8 = 1 << 5;
/// Telemetry flag: a level calibration was done since boot.
pub const FLAG_LEVEL_CALIBRATED: u8 = 1 << 6;
/// Telemetry flag: a battery is measured (the reading is above the "present" threshold).
pub const FLAG_BATTERY_PRESENT: u8 = 1 << 7;

/// An acknowledgement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ack {
    /// Type byte of the command answered.
    pub command_type: u8,
    /// Its sequence number.
    pub command_seq: u16,
    /// The verdict.
    pub code: AckCode,
}

/// What the drone is, for the bench report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Info {
    /// Protocol version.
    pub proto: u8,
    /// Firmware version: major, minor, patch.
    pub fw: [u8; 3],
    /// Board: 0 = classic ESP32 DevKit V1 on XW_Z1 V2.0, 255 = simulated.
    pub board: u8,
    /// What the IMU answered to WHO_AM_I (0 = nothing).
    pub who_am_i: u8,
    /// Largest duty a motor test accepts, thousandths.
    pub motor_test_max_permille: u16,
    /// Longest motor test, milliseconds.
    pub motor_test_max_ms: u16,
    /// Control loop rate.
    pub loop_hz: u16,
}

/// A gain and the range it may be set to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Param {
    /// Which gain.
    pub id: ParamId,
    /// Its value now.
    pub value: f32,
    /// Smallest value accepted.
    pub min: f32,
    /// Largest value accepted.
    pub max: f32,
}

/// Drone to ground station, 50 Hz over UDP and 25 Hz over serial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Telemetry {
    /// Milliseconds since boot.
    pub ms: u32,
    /// State.
    pub state: State,
    /// Why it last disarmed.
    pub reason: Reason,
    /// The `FLAG_*` bits.
    pub flags: u8,
    /// Roll, pitch, yaw, hundredths of a degree.
    pub rpy_cdeg: [i16; 3],
    /// Body rates after bias removal, tenths of a degree per second.
    pub gyro_ddps: [i16; 3],
    /// Specific force in the body frame, thousandths of g.
    pub accel_mg: [i16; 3],
    /// Raw gyro counts, chip frame.
    pub raw_gyro: [i16; 3],
    /// Raw accelerometer counts, chip frame.
    pub raw_accel: [i16; 3],
    /// Motor duty, thousandths, M1 to M4.
    pub duty_permille: [u16; 4],
    /// Battery, millivolt (0 = not measured).
    pub vbat_mv: u16,
    /// The throttle cap in force.
    pub throttle_cap_permille: u16,
    /// How long the last control tick took, microseconds.
    pub loop_us: u16,
    /// The longest gap between two ticks since the previous telemetry frame, microseconds.
    pub period_us: u16,
}

/// The answer to an accepted `PropsOff { confirmed: true }`: the token this ground station
/// must put in its motor tests. It dies when another confirmation is accepted, when the
/// confirmation is taken back, when the drone arms, and when no valid frame arrives for the
/// session timeout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    /// Sequence number of the `PropsOff` command answered.
    pub command_seq: u16,
    /// The token, never zero.
    pub token: u16,
}

/// Sent after every telemetry frame (protocol 2): what does not fit the telemetry frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    /// Milliseconds since boot, the same clock as [`Telemetry::ms`].
    pub ms: u32,
    /// Control ticks since boot (wraps). Two frames give the measured mean loop rate:
    /// `(ticks_b - ticks_a) * 1000 / (ms_b - ms_a)`.
    pub ticks: u32,
    /// The motor a running test drives, 0 = M1 .. 3 = M4, or [`NO_MOTOR`].
    pub test_motor: u8,
    /// Milliseconds until the running test ends (0 when none runs).
    pub test_left_ms: u16,
}

/// Anything the drone sends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reply {
    /// A telemetry frame.
    Telemetry(Telemetry),
    /// An acknowledgement.
    Ack(Ack),
    /// What the drone is.
    Info(Info),
    /// A gain.
    Param(Param),
    /// The propellers-off session token.
    Token(Token),
    /// Loop count and motor test progress.
    Status(Status),
}

/// Write a reply frame. Returns its length, or 0 if `buf` is too short.
pub fn encode_reply(seq: u16, reply: &Reply, buf: &mut [u8]) -> usize {
    match reply {
        Reply::Telemetry(t) => {
            let mut w = Writer::start(buf, T_TELEMETRY, seq);
            w.u32(t.ms);
            w.u8(t.state as u8);
            w.u8(t.reason as u8);
            w.u8(t.flags);
            for group in [t.rpy_cdeg, t.gyro_ddps, t.accel_mg, t.raw_gyro, t.raw_accel] {
                for v in group {
                    w.i16(v);
                }
            }
            for v in t.duty_permille {
                w.u16(v);
            }
            w.u16(t.vbat_mv);
            w.u16(t.throttle_cap_permille);
            w.u16(t.loop_us);
            w.u16(t.period_us);
            w.finish()
        }
        Reply::Ack(a) => {
            let mut w = Writer::start(buf, T_ACK, seq);
            w.u8(a.command_type);
            w.u16(a.command_seq);
            w.u8(a.code as u8);
            w.finish()
        }
        Reply::Info(i) => {
            let mut w = Writer::start(buf, T_INFO, seq);
            w.u8(i.proto);
            for v in i.fw {
                w.u8(v);
            }
            w.u8(i.board);
            w.u8(i.who_am_i);
            w.u16(i.motor_test_max_permille);
            w.u16(i.motor_test_max_ms);
            w.u16(i.loop_hz);
            w.finish()
        }
        Reply::Param(p) => {
            let mut w = Writer::start(buf, T_PARAM, seq);
            w.u8(p.id as u8);
            w.f32(p.value);
            w.f32(p.min);
            w.f32(p.max);
            w.finish()
        }
        Reply::Token(t) => {
            let mut w = Writer::start(buf, T_TOKEN, seq);
            w.u16(t.command_seq);
            w.u16(t.token);
            w.finish()
        }
        Reply::Status(s) => {
            let mut w = Writer::start(buf, T_STATUS, seq);
            w.u32(s.ms);
            w.u32(s.ticks);
            w.u8(s.test_motor);
            w.u16(s.test_left_ms);
            w.finish()
        }
    }
}

/// Parse a frame from the drone: `(sequence number, reply)`.
///
/// # Errors
///
/// A [`DecodeError`] for anything that is not exactly one well-formed reply.
pub fn decode_reply(frame: &[u8]) -> Result<(u16, Reply), DecodeError> {
    let (frame_type, seq, p) = open(frame)?;
    let mut r = Reader::new(p);
    let reply = match frame_type {
        T_TELEMETRY => {
            expect_len(p, 53)?;
            let ms = r.u32();
            let state = State::from_u8(r.u8()).ok_or(DecodeError::Value)?;
            let reason = Reason::from_u8(r.u8()).ok_or(DecodeError::Value)?;
            Reply::Telemetry(Telemetry {
                ms,
                state,
                reason,
                flags: r.u8(),
                rpy_cdeg: r.i16x3(),
                gyro_ddps: r.i16x3(),
                accel_mg: r.i16x3(),
                raw_gyro: r.i16x3(),
                raw_accel: r.i16x3(),
                duty_permille: [r.u16(), r.u16(), r.u16(), r.u16()],
                vbat_mv: r.u16(),
                throttle_cap_permille: r.u16(),
                loop_us: r.u16(),
                period_us: r.u16(),
            })
        }
        T_ACK => {
            expect_len(p, 4)?;
            Reply::Ack(Ack {
                command_type: r.u8(),
                command_seq: r.u16(),
                code: AckCode::from_u8(r.u8()).ok_or(DecodeError::Value)?,
            })
        }
        T_INFO => {
            expect_len(p, 12)?;
            Reply::Info(Info {
                proto: r.u8(),
                fw: [r.u8(), r.u8(), r.u8()],
                board: r.u8(),
                who_am_i: r.u8(),
                motor_test_max_permille: r.u16(),
                motor_test_max_ms: r.u16(),
                loop_hz: r.u16(),
            })
        }
        T_PARAM => {
            expect_len(p, 13)?;
            Reply::Param(Param {
                id: ParamId::from_u8(r.u8()).ok_or(DecodeError::Value)?,
                value: r.f32(),
                min: r.f32(),
                max: r.f32(),
            })
        }
        T_TOKEN => {
            expect_len(p, 4)?;
            Reply::Token(Token {
                command_seq: r.u16(),
                token: r.u16(),
            })
        }
        T_STATUS => {
            expect_len(p, 11)?;
            Reply::Status(Status {
                ms: r.u32(),
                ticks: r.u32(),
                test_motor: r.u8(),
                test_left_ms: r.u16(),
            })
        }
        _ => return Err(DecodeError::Type),
    };
    Ok((seq, reply))
}
