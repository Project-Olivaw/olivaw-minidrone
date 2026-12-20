//! The enumerations the drone reports: state, why it disarmed, the verdict on a command.

/// The flight controller's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum State {
    /// Waiting for a calibration to finish.
    Calibrating = 0,
    /// Motors off.
    Disarmed = 1,
    /// Flying.
    Armed = 2,
    /// Level, thrust ramping to zero.
    Failsafe = 3,
    /// A bench motor test is running.
    MotorTest = 4,
}

/// Why the drone last left the armed state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reason {
    /// It has not been armed since boot.
    Boot = 0,
    /// A stop command.
    Command = 1,
    /// No setpoint for too long.
    LinkLoss = 2,
    /// Tilted past the limit.
    Tilt = 3,
    /// The IMU stopped answering.
    ImuFault = 4,
    /// The battery reached the critical voltage.
    Battery = 5,
}

/// Answer to a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AckCode {
    /// Done.
    Ok = 0,
    /// Refused: a calibration has not finished.
    Calibrating = 1,
    /// Refused: the throttle is not low.
    ThrottleHigh = 2,
    /// Refused: not level.
    NotLevel = 3,
    /// Refused: moving.
    Moving = 4,
    /// Refused: the IMU is not answering.
    ImuFault = 5,
    /// Refused: battery low.
    BatteryLow = 6,
    /// Refused: no setpoint is arriving.
    NoSetpoint = 7,
    /// Refused: not possible in the current state.
    Busy = 8,
    /// Refused: a value is out of range.
    BadValue = 9,
    /// Refused: nobody confirmed that the propellers are off.
    PropsNotConfirmed = 10,
    /// Refused: the drone is armed.
    Armed = 11,
}

macro_rules! from_u8 {
    ($ty:ident: $($v:literal => $name:ident),+) => {
        impl $ty {
            /// From the wire.
            pub const fn from_u8(v: u8) -> Option<Self> {
                match v { $($v => Some(Self::$name),)+ _ => None }
            }
        }
    };
}
from_u8!(State: 0 => Calibrating, 1 => Disarmed, 2 => Armed, 3 => Failsafe, 4 => MotorTest);
from_u8!(Reason: 0 => Boot, 1 => Command, 2 => LinkLoss, 3 => Tilt, 4 => ImuFault, 5 => Battery);
from_u8!(AckCode: 0 => Ok, 1 => Calibrating, 2 => ThrottleHigh, 3 => NotLevel, 4 => Moving, 5 => ImuFault,
    6 => BatteryLow, 7 => NoSetpoint, 8 => Busy, 9 => BadValue, 10 => PropsNotConfirmed, 11 => Armed);
