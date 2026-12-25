//! Arming and failsafe: who is allowed to spin the motors, and when they stop.
//!
//! ```text
//!            arm (throttle low, level, still, IMU, battery, link)
//!  Disarmed ------------------------------------------------------> Armed
//!     ^  ^                                                         |  |
//!     |  +---- stop / tilt past the limit / IMU lost --------------+  | link lost,
//!     |                                                               | battery critical
//!     +---- it is down / stop / tilt / IMU lost ------- Failsafe <----+
//!  Disarmed <---- time is up / stop / session expired ---- MotorTest
//!                 (from Disarmed only, and only with the token of the ground station that
//!                  last confirmed "propellers are off")
//! ```
//!
//! Failsafe comes down blind: level, on a little less thrust than the drone was hovering on, then to zero. If the
//! throttle could not have carried it (on the floor, on the rig), straight to zero. `docs/derivations/08-floor.md`.

use drone_control::{Descent, Setpoint};
use mini_params as p;
use mini_proto::{AckCode, Command, Reason, State};

use crate::config::DESCENT;

/// What the supervisor needs to know about the world each tick.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent facts, not a state
pub struct Observed {
    /// Milliseconds since boot (wraps; all comparisons use wrapping differences).
    pub now_ms: u32,
    /// The IMU answered recently.
    pub imu_ok: bool,
    /// The gyro bias is known, the estimator has an attitude, and no calibration is running.
    pub calibrated: bool,
    /// Roll and pitch are inside the arming limit.
    pub level: bool,
    /// The gyro is quiet.
    pub still: bool,
    /// Cosine of the tilt from vertical.
    pub cos_tilt: f32,
    /// Battery, millivolt; `None` when no battery is connected (USB only).
    pub vbat_mv: Option<u16>,
    /// The throttle that carries the drone, a share of full thrust ([`drone_control::LiftWatch`]).
    pub hover: f32,
    /// How fast it climbs, m/s.
    pub climb_m_s: f32,
    /// The accelerometer feels a knock.
    pub bump: bool,
}

/// What the motors should do this tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Drive {
    /// All four at zero.
    Off,
    /// Closed loop: follow the setpoint with this throttle.
    Fly {
        /// Collective thrust, thousandths of full.
        throttle_permille: u16,
        /// Attitude setpoint.
        setpoint: Setpoint,
    },
    /// Open loop: a fixed duty on one motor.
    Test {
        /// 0 = M1 ... 3 = M4.
        motor: u8,
        /// Duty, thousandths.
        duty_permille: u16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Sticks {
    throttle_permille: u16,
    setpoint: Setpoint,
    at_ms: u32,
}

/// The state machine.
#[derive(Debug, Clone, Copy)]
pub struct Supervisor {
    state: State,
    reason: Reason,
    sticks: Option<Sticks>,
    throttle_cap_permille: u16,
    descent: Descent,
    test: (u8, u16, u32),
    battery_critical_since: Option<u32>,
    calibrated: bool,
    /// The propellers-off token in force; zero when nobody holds one.
    token: u16,
    tokens_issued: u16,
    last_frame_ms: Option<u32>,
}

impl Default for Supervisor {
    fn default() -> Self {
        Self::new()
    }
}

fn centi_deg(v: i16) -> f32 {
    (f32::from(v) / 100.0).to_radians()
}

impl Supervisor {
    /// Disarmed, propellers not confirmed off, as at power-on.
    pub const fn new() -> Self {
        Self {
            state: State::Disarmed,
            reason: Reason::Boot,
            sticks: None,
            throttle_cap_permille: 1000,
            descent: Descent::IDLE,
            test: (0, 0, 0),
            battery_critical_since: None,
            calibrated: false,
            token: 0,
            tokens_issued: 0,
            last_frame_ms: None,
        }
    }

    /// The state for telemetry (`Calibrating` while disarmed and not ready to arm yet).
    pub fn state(&self) -> State {
        if self.state == State::Disarmed && !self.calibrated {
            State::Calibrating
        } else {
            self.state
        }
    }

    /// True in the states where nothing may spin: disarmed, calibrated or not.
    pub fn is_disarmed(&self) -> bool {
        self.state == State::Disarmed
    }

    /// Why the drone last left the armed state.
    pub const fn reason(&self) -> Reason {
        self.reason
    }

    /// The throttle cap in force.
    pub const fn throttle_cap_permille(&self) -> u16 {
        self.throttle_cap_permille
    }

    /// Under this the battery counts as low: at rest what arming needs, under load the warning.
    pub const fn battery_limit_mv(&self) -> u16 {
        match self.state {
            State::Armed | State::Failsafe => p::BATTERY_LOW_MV,
            State::Disarmed | State::Calibrating | State::MotorTest => p::BATTERY_ARM_MV,
        }
    }

    /// True while some ground station holds a propellers-off token.
    pub const fn props_off(&self) -> bool {
        self.token != 0
    }

    /// The propellers-off token in force (zero: none). Given only to the ground station that
    /// confirmed, in the answer to its confirmation.
    pub const fn token(&self) -> u16 {
        self.token
    }

    /// The motor a running test drives and the milliseconds it has left.
    pub fn test_status(&self, now_ms: u32) -> Option<(u8, u16)> {
        let (motor, _, until) = self.test;
        let left = until.wrapping_sub(now_ms);
        (self.state == State::MotorTest && left <= p::MOTOR_TEST_MAX_MS).then_some((motor, left as u16))
    }

    /// A token that is not zero and not the one in force. It only has to tell one
    /// confirmation from the next; it is not a secret.
    fn issue_token(&mut self, now_ms: u32) -> u16 {
        self.tokens_issued = self.tokens_issued.wrapping_add(1);
        let mixed = u32::from(self.tokens_issued)
            .wrapping_mul(40_503)
            .wrapping_add(now_ms.wrapping_mul(2_654_435_761) >> 16);
        let mut token = mixed as u16;
        while token == 0 || token == self.token {
            token = token.wrapping_add(1);
        }
        token
    }

    /// True while setpoints are arriving.
    pub fn link_alive(&self, now_ms: u32) -> bool {
        self.sticks
            .is_some_and(|s| now_ms.wrapping_sub(s.at_ms) <= p::LINK_TIMEOUT_MS)
    }

    /// A calibration started: not ready to arm until a tick says otherwise.
    pub fn uncalibrate(&mut self) {
        self.calibrated = false;
    }

    /// A valid frame arrived: the session is alive.
    pub fn note_frame(&mut self, now_ms: u32) {
        self.last_frame_ms = Some(now_ms);
    }

    fn disarm(&mut self, reason: Reason) {
        self.state = State::Disarmed;
        self.reason = reason;
    }

    /// Apply a command. Setpoints are not acknowledged (`None`). Commands this state machine
    /// does not own (calibration, information, parameters) are answered `Busy` here; `Core`
    /// handles them before they get this far.
    pub fn command(&mut self, command: Command, obs: &Observed) -> Option<AckCode> {
        match command {
            Command::Setpoint {
                throttle_permille,
                roll_cdeg,
                pitch_cdeg,
                yaw_rate_ddps,
            } => {
                let a = p::MAX_ANGLE_RAD;
                let y = p::MAX_YAW_RATE_RAD_S;
                self.sticks = Some(Sticks {
                    throttle_permille: throttle_permille.min(1000),
                    setpoint: Setpoint {
                        roll_rad: centi_deg(roll_cdeg).clamp(-a, a),
                        pitch_rad: centi_deg(pitch_cdeg).clamp(-a, a),
                        yaw_rate_rad_s: (f32::from(yaw_rate_ddps) / 10.0).to_radians().clamp(-y, y),
                    },
                    at_ms: obs.now_ms,
                });
                None
            }
            Command::Stop => {
                if self.state != State::Disarmed {
                    self.disarm(Reason::Command);
                }
                Some(AckCode::Ok)
            }
            Command::Arm => Some(self.try_arm(obs)),
            Command::MotorTest {
                motor,
                duty_permille,
                duration_ms,
                token,
            } => Some(self.try_motor_test(token, motor, duty_permille, duration_ms, obs.now_ms)),
            Command::ThrottleCap { permille } => {
                if permille > 1000 {
                    return Some(AckCode::BadValue);
                }
                self.throttle_cap_permille = permille;
                Some(AckCode::Ok)
            }
            Command::Ping => Some(AckCode::Ok),
            Command::PropsOff { confirmed } => {
                if confirmed && matches!(self.state, State::Armed | State::Failsafe) {
                    return Some(AckCode::Armed);
                }
                // a new confirmation replaces the token given before: one ground station at a time
                self.token = if confirmed {
                    self.issue_token(obs.now_ms)
                } else {
                    0
                };
                if !confirmed && self.state == State::MotorTest {
                    self.state = State::Disarmed; // taking the confirmation back stops a running test
                }
                Some(AckCode::Ok)
            }
            Command::Calibrate { .. }
            | Command::GetInfo
            | Command::SetParam { .. }
            | Command::GetParam { .. } => Some(AckCode::Busy),
        }
    }

    fn try_motor_test(
        &mut self,
        token: u16,
        motor: u8,
        duty_permille: u16,
        duration_ms: u16,
        now_ms: u32,
    ) -> AckCode {
        match self.state {
            State::Armed => return AckCode::Armed,
            State::Failsafe => return AckCode::Busy,
            State::Disarmed | State::MotorTest | State::Calibrating => {}
        }
        if self.token == 0 || token != self.token {
            return AckCode::PropsNotConfirmed;
        }
        if motor > 3 || duration_ms == 0 || duty_permille > p::MOTOR_TEST_MAX_PERMILLE {
            return AckCode::BadValue;
        }
        let until = now_ms.wrapping_add(u32::from(duration_ms).min(p::MOTOR_TEST_MAX_MS));
        self.test = (motor, duty_permille, until);
        self.state = State::MotorTest;
        AckCode::Ok
    }

    fn try_arm(&mut self, obs: &Observed) -> AckCode {
        if self.state != State::Disarmed {
            return AckCode::Busy;
        }
        if !obs.imu_ok {
            return AckCode::ImuFault;
        }
        if !obs.calibrated {
            return AckCode::Calibrating;
        }
        // no battery measured means USB power only: nothing to fly on
        if obs.vbat_mv.is_none_or(|v| v < p::BATTERY_ARM_MV) {
            return AckCode::BatteryLow;
        }
        let Some(sticks) = self.sticks.filter(|_| self.link_alive(obs.now_ms)) else {
            return AckCode::NoSetpoint;
        };
        if sticks.throttle_permille > p::ARM_THROTTLE_PERMILLE {
            return AckCode::ThrottleHigh;
        }
        if !obs.level {
            return AckCode::NotLevel;
        }
        if !obs.still {
            return AckCode::Moving;
        }
        self.state = State::Armed;
        self.battery_critical_since = None;
        // arming means propellers: whoever tests motors next has to confirm again
        self.token = 0;
        AckCode::Ok
    }

    fn expire_session(&mut self, now: u32) {
        let alive = self
            .last_frame_ms
            .is_some_and(|t| now.wrapping_sub(t) <= p::SESSION_TIMEOUT_MS);
        if !alive {
            self.token = 0;
            if self.state == State::MotorTest {
                self.state = State::Disarmed;
            }
        }
    }

    /// One control tick: decide what the motors do.
    pub fn tick(&mut self, obs: &Observed) -> Drive {
        self.calibrated = obs.calibrated && obs.imu_ok;
        let now = obs.now_ms;
        self.expire_session(now);
        let flying = matches!(self.state, State::Armed | State::Failsafe);
        if flying && !obs.imu_ok {
            self.disarm(Reason::ImuFault);
        } else if flying && obs.cos_tilt < p::TILT_LIMIT_COS {
            self.disarm(Reason::Tilt);
        }
        match self.state {
            State::Armed => self.tick_armed(obs),
            State::Failsafe => self.come_down(obs),
            State::MotorTest => {
                let (motor, duty, until) = self.test;
                // `until - now` wraps to a huge number once the time is up
                if until.wrapping_sub(now) > p::MOTOR_TEST_MAX_MS || until == now {
                    self.state = State::Disarmed;
                    return Drive::Off;
                }
                Drive::Test {
                    motor,
                    duty_permille: duty,
                }
            }
            State::Disarmed | State::Calibrating => Drive::Off,
        }
    }

    fn tick_armed(&mut self, obs: &Observed) -> Drive {
        let now = obs.now_ms;
        let critical = obs.vbat_mv.is_none_or(|v| v < p::BATTERY_CRITICAL_MV);
        self.battery_critical_since = if critical {
            self.battery_critical_since.or(Some(now))
        } else {
            None
        };
        let flat = self
            .battery_critical_since
            .is_some_and(|t| now.wrapping_sub(t) >= p::BATTERY_CRITICAL_HOLD_MS);
        let cap = self.throttle_cap_permille;
        match self.sticks.filter(|_| self.link_alive(now)) {
            Some(s) if !flat => Drive::Fly {
                throttle_permille: s.throttle_permille.min(cap),
                setpoint: s.setpoint,
            },
            other => {
                self.state = State::Failsafe;
                self.reason = if other.is_some() {
                    Reason::Battery
                } else {
                    Reason::LinkLoss
                };
                let last = self.sticks.map_or(0, |s| s.throttle_permille.min(cap));
                // never more thrust than the pilot was giving
                let from = (f32::from(last) / 1000.0).min(obs.hover);
                self.descent = Descent::start(&DESCENT, now, from, from >= p::LIFT_GATE, obs.climb_m_s);
                self.come_down(obs)
            }
        }
    }

    /// The failsafe's throttle now, level; disarmed when it is over.
    fn come_down(&mut self, obs: &Observed) -> Drive {
        let throttle = self
            .descent
            .throttle(&DESCENT, obs.now_ms, obs.climb_m_s, obs.bump);
        let Some(throttle) = throttle else {
            self.state = State::Disarmed; // the reason was set on the way in
            return Drive::Off;
        };
        Drive::Fly {
            throttle_permille: (throttle * 1000.0) as u16,
            setpoint: Setpoint::default(),
        }
    }
}
