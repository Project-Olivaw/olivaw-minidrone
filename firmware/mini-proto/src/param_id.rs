//! The values a ground station can read and change.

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
