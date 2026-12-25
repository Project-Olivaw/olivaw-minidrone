//! [`Core`]: estimator, cascade, mixer, calibrations and supervisor behind two calls.

use drone_control::math::norm;
use drone_control::{Cascade, Integrals, LiftWatch, Mahony, Quat, Setpoint};
use mini_imu::{RawSample, to_body};
use mini_params as p;
use mini_proto::{Ack, AckCode, Info, Param, State, Token};

use crate::calib::{GyroCalibrator, LevelCalibrator, LevelResult};
use crate::commands::T_CALIBRATE;
use crate::config::{LIFT, MAHONY, MIXER, THRUST};
use crate::supervisor::{Drive, Observed, Supervisor};
use crate::tuning::Tuning;

/// What the board measured for this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// Milliseconds since boot.
    pub now_ms: u32,
    /// The IMU reading, raw counts in the chip's axes, or `None` if the read failed.
    pub imu: Option<RawSample>,
    /// Battery voltage, millivolt (`crate::battery`), if the board measured it.
    pub vbat_mv: Option<u16>,
}

/// What a command produced.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    /// Nothing to send (a setpoint).
    Silent,
    /// An acknowledgement code.
    Ack(AckCode),
    /// The information frame.
    Info(Info),
    /// A parameter value.
    Param(Param),
    /// The propellers-off token, for the ground station that confirmed.
    Token(Token),
}

/// The whole flight controller.
#[derive(Debug, Clone, Copy)]
pub struct Core {
    pub(crate) supervisor: Supervisor,
    pub(crate) calibrator: GyroCalibrator,
    pub(crate) level: Option<(LevelCalibrator, u16)>,
    pub(crate) gyro_request: Option<u16>,
    pub(crate) level_done: bool,
    pub(crate) accel_trim_g: [f32; 3],
    pub(crate) tuning: Tuning,
    pub(crate) estimator: Mahony,
    pub(crate) cascade: Cascade,
    lift: LiftWatch,
    pub(crate) raw: RawSample,
    pub(crate) gyro_rad_s: [f32; 3],
    pub(crate) accel_g: [f32; 3],
    imu_missed: u32,
    imu_seen: bool,
    pub(crate) saturated: bool,
    pub(crate) duty_permille: [u16; 4],
    pub(crate) observed: Observed,
    pub(crate) timing_us: (u16, u16),
    pub(crate) ticks: u32,
    pub(crate) who_am_i: u8,
    pub(crate) board: u8,
    pub(crate) reply_seq: u16,
    pub(crate) pending: Option<Ack>,
    pub(crate) bad_frames: u32,
}

impl Default for Core {
    fn default() -> Self {
        Self::new()
    }
}

impl Core {
    /// Power-on state: disarmed, motors off, gyro not calibrated, propellers not confirmed off.
    pub const fn new() -> Self {
        let tuning = Tuning::designed();
        Self {
            supervisor: Supervisor::new(),
            calibrator: GyroCalibrator::new(),
            level: None,
            gyro_request: None,
            level_done: false,
            accel_trim_g: [0.0; 3],
            tuning,
            estimator: Mahony::new(MAHONY),
            cascade: Cascade::new(tuning.cascade()),
            lift: LiftWatch::new(LIFT),
            raw: RawSample {
                accel: [0; 3],
                gyro: [0; 3],
                temp: 0,
            },
            gyro_rad_s: [0.0; 3],
            accel_g: [0.0, 0.0, 1.0],
            imu_missed: 0,
            imu_seen: false,
            saturated: false,
            duty_permille: [0; 4],
            observed: Observed {
                now_ms: 0,
                imu_ok: false,
                calibrated: false,
                level: false,
                still: false,
                cos_tilt: 1.0,
                vbat_mv: None,
                hover: 0.0,
                climb_m_s: 0.0,
                bump: false,
            },
            timing_us: (0, 0),
            ticks: 0,
            who_am_i: 0,
            board: 0,
            reply_seq: 0,
            pending: None,
            bad_frames: 0,
        }
    }

    fn defer_ack(&mut self, command_seq: u16, code: AckCode) {
        self.pending = Some(Ack {
            command_type: T_CALIBRATE,
            command_seq,
            code,
        });
    }

    /// A new level trim. The drone is at rest and disarmed, so the estimator starts again from
    /// the trimmed accelerometer instead of creeping there over seconds.
    pub(crate) fn set_trim(&mut self, trim_g: [f32; 3]) {
        self.accel_trim_g = trim_g;
        self.level_done = true;
        self.estimator = Mahony::new(MAHONY);
    }

    fn sense(&mut self, inputs: &Inputs) {
        match inputs.imu {
            Some(raw) => {
                self.imu_missed = 0;
                self.imu_seen = true;
                self.raw = raw;
                let sample = to_body(&raw);
                let had_bias = self.calibrator.bias().is_some();
                self.calibrator.add(sample.gyro_rad_s);
                if !had_bias
                    && self.calibrator.bias().is_some()
                    && let Some(seq) = self.gyro_request.take()
                {
                    self.defer_ack(seq, AckCode::Ok);
                }
                if let Some((mut cal, seq)) = self.level.take() {
                    match cal.add(sample.accel_g, sample.gyro_rad_s) {
                        None => self.level = Some((cal, seq)),
                        Some(LevelResult::Trim(trim)) => {
                            self.set_trim(trim);
                            self.defer_ack(seq, AckCode::Ok);
                        }
                        Some(LevelResult::Moved) => self.defer_ack(seq, AckCode::Moving),
                        Some(LevelResult::NotLevel) => self.defer_ack(seq, AckCode::NotLevel),
                    }
                }
                let (a, t) = (sample.accel_g, self.accel_trim_g);
                self.accel_g = [a[0] - t[0], a[1] - t[1], a[2] - t[2]];
                if let Some(bias) = self.calibrator.bias() {
                    let g = sample.gyro_rad_s;
                    self.gyro_rad_s = [g[0] - bias[0], g[1] - bias[1], g[2] - bias[2]];
                    self.estimator.update(self.gyro_rad_s, self.accel_g, p::DT_S);
                }
            }
            None => self.imu_missed = self.imu_missed.saturating_add(1),
        }
        let q = self.estimator.attitude();
        let [roll, pitch, _] = q.to_euler();
        self.observed = Observed {
            now_ms: inputs.now_ms,
            imu_ok: self.imu_seen && self.imu_missed < p::IMU_FAULT_TICKS,
            calibrated: self.calibrator.bias().is_some()
                && self.estimator.is_seeded()
                && self.level.is_none(),
            level: roll.abs() < p::ARM_LEVEL_RAD && pitch.abs() < p::ARM_LEVEL_RAD,
            still: norm(self.gyro_rad_s) < p::ARM_STILL_RAD_S,
            cos_tilt: q.cos_tilt(),
            vbat_mv: inputs.vbat_mv.filter(|v| *v >= p::BATTERY_PRESENT_MV),
            hover: self.lift.hover(),
            climb_m_s: self.lift.climb_m_s(),
            bump: norm(self.accel_g) > p::TOUCHDOWN_G,
        };
    }

    /// One control tick, every `mini_params::LOOP_PERIOD_US`: the duty of M1 to M4 in thousandths.
    pub fn tick(&mut self, inputs: &Inputs) -> [u16; 4] {
        self.ticks = self.ticks.wrapping_add(1);
        self.sense(inputs);
        let drive = self.supervisor.tick(&self.observed);
        self.duty_permille = match drive {
            Drive::Fly {
                throttle_permille,
                setpoint,
            } if throttle_permille >= p::MOTOR_STOP_PERMILLE => {
                self.fly(f32::from(throttle_permille) / 1000.0, setpoint)
            }
            Drive::Test { motor, duty_permille } => {
                self.reset_loops();
                let mut duty = [0; 4];
                if let Some(d) = duty.get_mut(usize::from(motor)) {
                    *d = duty_permille.min(p::MOTOR_TEST_MAX_PERMILLE);
                }
                duty
            }
            Drive::Off | Drive::Fly { .. } => {
                if self.observed.still {
                    self.lift.at_rest(self.accel_g, p::DT_S);
                }
                self.reset_loops();
                [0; 4]
            }
        };
        self.duty_permille
    }

    /// The closed loops with this throttle, a share of full thrust.
    fn fly(&mut self, throttle: f32, setpoint: Setpoint) -> [u16; 4] {
        let q = self.estimator.attitude();
        let blind = self.supervisor.state() == State::Failsafe;
        if blind {
            self.lift.sense_blind(self.accel_g, q, p::DT_S);
        } else {
            self.lift.sense(throttle, self.accel_g, q, p::DT_S);
        }
        let learn = self.lift.integrals(throttle, p::DT_S);
        let integrals = if blind {
            Integrals::Hold // it may touch down at any moment: what it knows is enough to come down
        } else if f32::from(self.supervisor.throttle_cap_permille()) < 1000.0 * p::LIFT_GATE {
            Integrals::Run // on the rig: it cannot fly, and this is where the integral is tried first
        } else {
            learn
        };
        let torque = self
            .cascade
            .update(setpoint, q, self.gyro_rad_s, p::DT_S, self.saturated, integrals);
        let mixed = MIXER.mix(throttle * 4.0 * p::MOTOR_MAX_THRUST_N, torque);
        self.saturated = mixed.saturated;
        mixed.thrust_n.map(|f| THRUST.duty_permille(f))
    }

    fn reset_loops(&mut self) {
        self.cascade.reset();
        self.lift.reset();
        self.saturated = false;
    }

    /// The duties decided by the last tick (zeros after a stop).
    pub const fn duty_permille(&self) -> [u16; 4] {
        self.duty_permille
    }

    /// The state, for LEDs and logs.
    pub fn state(&self) -> State {
        self.supervisor.state()
    }

    /// The attitude estimate.
    pub const fn attitude(&self) -> Quat {
        self.estimator.attitude()
    }

    /// Frames dropped because they were damaged or unknown.
    pub const fn bad_frames(&self) -> u32 {
        self.bad_frames
    }
}
