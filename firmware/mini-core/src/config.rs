//! The generated constants (`mini_params`) put into the control crate's types.

use drone_control::{MahonyConfig, Mixer, ThrustCurve};
use mini_params as p;

/// The mixer for this airframe: M1 front right, M2 rear right, M3 rear left, M4 front left.
pub const MIXER: Mixer = Mixer {
    roll_n_per_nm: p::MIX_ROLL_N_PER_NM,
    pitch_n_per_nm: p::MIX_PITCH_N_PER_NM,
    yaw_n_per_nm: p::MIX_YAW_N_PER_NM,
    max_thrust_n: p::MOTOR_MAX_THRUST_N,
};

/// The thrust curve of one motor.
pub const THRUST: ThrustCurve = ThrustCurve {
    max_thrust_n: p::MOTOR_MAX_THRUST_N,
    linear_fraction: p::THRUST_LINEAR_FRACTION,
};

/// The estimator gains.
pub const MAHONY: MahonyConfig = MahonyConfig {
    kp: p::MAHONY_KP,
    ki: p::MAHONY_KI,
    accel_trust_band_g: p::ACCEL_TRUST_BAND_G,
};

/// Firmware version reported in the information frame.
pub const FW_VERSION: [u8; 3] = [0, 1, 0];
