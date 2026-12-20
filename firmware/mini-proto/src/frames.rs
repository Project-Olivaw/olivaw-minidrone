//! Ground station to drone: the commands.

use crate::wire::{Reader, Writer, expect_len, open};

/// First byte of every frame.
pub const MAGIC: u8 = 0xD8;
/// Longest frame (telemetry is 59 bytes).
pub const MAX_FRAME: usize = 64;
/// The arm command carries this, so a stray frame cannot arm.
pub const ARM_KEY: u16 = 0xA55A;
/// The "propellers are off" confirmation carries this.
pub const PROPS_OFF_KEY: u16 = 0x0FF5;

pub(crate) const T_SETPOINT: u8 = 0x01;
pub(crate) const T_ARM: u8 = 0x02;
pub(crate) const T_STOP: u8 = 0x03;
pub(crate) const T_MOTOR_TEST: u8 = 0x04;
pub(crate) const T_THROTTLE_CAP: u8 = 0x05;
pub(crate) const T_PING: u8 = 0x06;
pub(crate) const T_PROPS_OFF: u8 = 0x07;
pub(crate) const T_CALIBRATE: u8 = 0x08;
pub(crate) const T_GET_INFO: u8 = 0x09;
pub(crate) const T_SET_PARAM: u8 = 0x0A;
pub(crate) const T_GET_PARAM: u8 = 0x0B;

/// A value that can be read, and changed while disarmed: the loop gains and the level trim.
/// Values live in RAM: a reboot restores the designed gains and a zero trim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ParamId {
    /// Roll and pitch rate loop, proportional.
    RateKp = 0,
    /// Roll and pitch rate loop, integral.
    RateKi = 1,
    /// Roll and pitch rate loop, derivative.
    RateKd = 2,
    /// Angle loop.
    AngleKp = 3,
    /// Yaw rate loop, proportional.
    YawKp = 4,
    /// Yaw rate loop, integral.
    YawKi = 5,
    /// Level trim, body x, g: what a level calibration found.
    AccelTrimX = 6,
    /// Level trim, body y, g.
    AccelTrimY = 7,
    /// Level trim, body z, g.
    AccelTrimZ = 8,
}

impl ParamId {
    /// Every parameter, in id order.
    pub const ALL: [Self; 9] = [
        Self::RateKp,
        Self::RateKi,
        Self::RateKd,
        Self::AngleKp,
        Self::YawKp,
        Self::YawKi,
        Self::AccelTrimX,
        Self::AccelTrimY,
        Self::AccelTrimZ,
    ];

    /// From the wire.
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::RateKp),
            1 => Some(Self::RateKi),
            2 => Some(Self::RateKd),
            3 => Some(Self::AngleKp),
            4 => Some(Self::YawKp),
            5 => Some(Self::YawKi),
            6 => Some(Self::AccelTrimX),
            7 => Some(Self::AccelTrimY),
            8 => Some(Self::AccelTrimZ),
            _ => None,
        }
    }
}

/// Ground station to drone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    /// The pilot's sticks, sent at 50 Hz. This is also the link heartbeat.
    Setpoint {
        /// Collective thrust, thousandths of full.
        throttle_permille: u16,
        /// Roll angle, hundredths of a degree, left side up positive (the drone moves right).
        roll_cdeg: i16,
        /// Pitch angle, hundredths of a degree, nose down positive (the drone moves forward).
        pitch_cdeg: i16,
        /// Yaw rate, tenths of a degree per second, counter-clockwise positive.
        yaw_rate_ddps: i16,
    },
    /// Arm (the key is checked while decoding).
    Arm,
    /// Motors off, now, from any state.
    Stop,
    /// Bench only: spin ONE motor at a fixed duty for a short time. Refused when armed and
    /// refused unless [`Command::PropsOff`] confirmed the propellers are off in this session.
    MotorTest {
        /// Which motor: 0 = M1 (front right), 1 = M2 (rear right), 2 = M3 (rear left), 3 = M4 (front left).
        motor: u8,
        /// Duty, thousandths.
        duty_permille: u16,
        /// How long, milliseconds.
        duration_ms: u16,
    },
    /// Limit the throttle (tethered tests).
    ThrottleCap {
        /// Largest throttle accepted, thousandths.
        permille: u16,
    },
    /// Ask for an acknowledgement.
    Ping,
    /// The person at the bench states that the propellers are off (or takes it back).
    PropsOff {
        /// True: propellers are off. False: clear the confirmation.
        confirmed: bool,
    },
    /// Start a calibration, disarmed only: 1 = gyro bias, 2 = accelerometer level.
    Calibrate {
        /// 1 = gyro, 2 = level.
        what: u8,
    },
    /// Ask for an [`crate::Info`] frame.
    GetInfo,
    /// Change a value, disarmed only. Answered with a [`crate::Param`] frame.
    SetParam {
        /// Which gain.
        id: ParamId,
        /// The new value.
        value: f32,
    },
    /// Read a gain. Answered with a [`crate::Param`] frame.
    GetParam {
        /// Which gain.
        id: ParamId,
    },
}

/// Why a frame was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Shorter than a header and a checksum, or the wrong length for its type.
    Length,
    /// The first byte is not the magic.
    Magic,
    /// The checksum does not match.
    Crc,
    /// Unknown frame type.
    Type,
    /// An arm or props-off frame without the right key.
    Key,
    /// A field holds a value outside its enumeration.
    Value,
}

/// Write a command frame into `buf`. Returns its length, or 0 if `buf` is too short.
pub fn encode_command(seq: u16, command: &Command, buf: &mut [u8]) -> usize {
    match *command {
        Command::Setpoint {
            throttle_permille,
            roll_cdeg,
            pitch_cdeg,
            yaw_rate_ddps,
        } => {
            let mut w = Writer::start(buf, T_SETPOINT, seq);
            w.u16(throttle_permille);
            w.i16(roll_cdeg);
            w.i16(pitch_cdeg);
            w.i16(yaw_rate_ddps);
            w.finish()
        }
        Command::Arm => {
            let mut w = Writer::start(buf, T_ARM, seq);
            w.u16(ARM_KEY);
            w.finish()
        }
        Command::Stop => Writer::start(buf, T_STOP, seq).finish(),
        Command::MotorTest {
            motor,
            duty_permille,
            duration_ms,
        } => {
            let mut w = Writer::start(buf, T_MOTOR_TEST, seq);
            w.u8(motor);
            w.u16(duty_permille);
            w.u16(duration_ms);
            w.finish()
        }
        Command::ThrottleCap { permille } => {
            let mut w = Writer::start(buf, T_THROTTLE_CAP, seq);
            w.u16(permille);
            w.finish()
        }
        Command::Ping => Writer::start(buf, T_PING, seq).finish(),
        Command::PropsOff { confirmed } => {
            let mut w = Writer::start(buf, T_PROPS_OFF, seq);
            w.u16(PROPS_OFF_KEY);
            w.u8(u8::from(confirmed));
            w.finish()
        }
        Command::Calibrate { what } => {
            let mut w = Writer::start(buf, T_CALIBRATE, seq);
            w.u8(what);
            w.finish()
        }
        Command::GetInfo => Writer::start(buf, T_GET_INFO, seq).finish(),
        Command::SetParam { id, value } => {
            let mut w = Writer::start(buf, T_SET_PARAM, seq);
            w.u8(id as u8);
            w.f32(value);
            w.finish()
        }
        Command::GetParam { id } => {
            let mut w = Writer::start(buf, T_GET_PARAM, seq);
            w.u8(id as u8);
            w.finish()
        }
    }
}

/// Parse a command frame: `(sequence number, type byte, command)`.
///
/// # Errors
///
/// A [`DecodeError`] for anything that is not exactly one well-formed command.
pub fn decode_command(frame: &[u8]) -> Result<(u16, u8, Command), DecodeError> {
    let (frame_type, seq, p) = open(frame)?;
    let mut r = Reader::new(p);
    let command = match frame_type {
        T_SETPOINT => {
            expect_len(p, 8)?;
            Command::Setpoint {
                throttle_permille: r.u16(),
                roll_cdeg: r.i16(),
                pitch_cdeg: r.i16(),
                yaw_rate_ddps: r.i16(),
            }
        }
        T_ARM => {
            expect_len(p, 2)?;
            if r.u16() != ARM_KEY {
                return Err(DecodeError::Key);
            }
            Command::Arm
        }
        T_STOP => {
            expect_len(p, 0)?;
            Command::Stop
        }
        T_MOTOR_TEST => {
            expect_len(p, 5)?;
            Command::MotorTest {
                motor: r.u8(),
                duty_permille: r.u16(),
                duration_ms: r.u16(),
            }
        }
        T_THROTTLE_CAP => {
            expect_len(p, 2)?;
            Command::ThrottleCap { permille: r.u16() }
        }
        T_PING => {
            expect_len(p, 0)?;
            Command::Ping
        }
        T_PROPS_OFF => {
            expect_len(p, 3)?;
            if r.u16() != PROPS_OFF_KEY {
                return Err(DecodeError::Key);
            }
            Command::PropsOff {
                confirmed: r.u8() != 0,
            }
        }
        T_CALIBRATE => {
            expect_len(p, 1)?;
            Command::Calibrate { what: r.u8() }
        }
        T_GET_INFO => {
            expect_len(p, 0)?;
            Command::GetInfo
        }
        T_SET_PARAM => {
            expect_len(p, 5)?;
            let id = ParamId::from_u8(r.u8()).ok_or(DecodeError::Value)?;
            Command::SetParam { id, value: r.f32() }
        }
        T_GET_PARAM => {
            expect_len(p, 1)?;
            Command::GetParam {
                id: ParamId::from_u8(r.u8()).ok_or(DecodeError::Value)?,
            }
        }
        _ => return Err(DecodeError::Type),
    };
    Ok((seq, frame_type, command))
}
