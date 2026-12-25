//! Gains that can be changed at run time, disarmed, inside a band around the designed values.
//! They live in RAM: a reboot restores what `sim/` designed. A value that proves better on the
//! rig goes back into `hardware/params.toml` (docs/11-tuning.md).

use drone_control::{CascadeConfig, PidConfig};
use mini_params as p;
use mini_proto::ParamId;

/// The six loop gains, in [`ParamId`] order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuning {
    values: [f32; 6],
}

const DESIGNED: [f32; 6] = [
    p::RATE_KP,
    p::RATE_KI,
    p::RATE_KD,
    p::ANGLE_KP,
    p::YAW_KP,
    p::YAW_KI,
];

impl Default for Tuning {
    fn default() -> Self {
        Self::designed()
    }
}

impl Tuning {
    /// The designed gains.
    pub const fn designed() -> Self {
        Self { values: DESIGNED }
    }

    /// The index of a gain, or `None` for an id that is not a gain.
    const fn index(id: ParamId) -> Option<usize> {
        let i = id as usize;
        if i < 6 { Some(i) } else { None }
    }

    /// The value of a gain.
    pub fn get(&self, id: ParamId) -> Option<f32> {
        Self::index(id).map(|i| self.values[i])
    }

    /// The band a gain may be set in.
    pub fn bounds(id: ParamId) -> Option<(f32, f32)> {
        Self::index(id).map(|i| (DESIGNED[i] * p::PARAM_SCALE_MIN, DESIGNED[i] * p::PARAM_SCALE_MAX))
    }

    /// Set a gain. False (and nothing changes) if the value is outside the band or not a number.
    pub fn set(&mut self, id: ParamId, value: f32) -> bool {
        let (Some(i), Some((lo, hi))) = (Self::index(id), Self::bounds(id)) else {
            return false;
        };
        if !(value >= lo && value <= hi) {
            return false;
        }
        self.values[i] = value;
        true
    }

    /// The loops with these gains.
    pub const fn cascade(&self) -> CascadeConfig {
        let v = &self.values;
        CascadeConfig {
            angle_kp: v[3],
            max_rate_rad_s: p::MAX_RATE_RAD_S,
            rate: PidConfig {
                kp: v[0],
                ki: v[1],
                kd: v[2],
                d_cutoff_hz: p::D_CUTOFF_HZ,
                out_limit: p::MAX_ANGULAR_ACCEL_RAD_S2,
                i_limit: p::MAX_TRIM_RAD_S2,
            },
            yaw: PidConfig {
                kp: v[4],
                ki: v[5],
                kd: 0.0,
                d_cutoff_hz: p::D_CUTOFF_HZ,
                out_limit: p::MAX_YAW_ACCEL_RAD_S2,
                i_limit: p::MAX_YAW_ACCEL_RAD_S2,
            },
            inertia_kg_m2: p::INERTIA_KG_M2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gain_moves_only_inside_its_band() {
        let mut t = Tuning::designed();
        let (lo, hi) = Tuning::bounds(ParamId::RateKp).unwrap();
        assert!((lo - 0.25 * p::RATE_KP).abs() < 1e-4 && (hi - 4.0 * p::RATE_KP).abs() < 1e-3);
        assert!(t.set(ParamId::RateKp, 1.5 * p::RATE_KP));
        assert!((t.cascade().rate.kp - 1.5 * p::RATE_KP).abs() < 1e-4);
        for bad in [0.0, -1.0, hi * 1.01, lo * 0.99, f32::NAN, f32::INFINITY] {
            assert!(!t.set(ParamId::RateKp, bad), "{bad}");
        }
        assert!((t.get(ParamId::RateKp).unwrap() - 1.5 * p::RATE_KP).abs() < 1e-4);
        assert!(!t.set(ParamId::AccelTrimX, 0.0), "a trim is not a gain");
    }
}
