//! Commands and frames: what the ground station may ask for, and what it gets back.

use drone_control::Cascade;
use mini_params as p;
use mini_proto::{Ack, AckCode, Command, Param, ParamId, Reply, State, Token, decode_command, encode_reply};

use crate::calib::{GyroCalibrator, LevelCalibrator};
use crate::core::{Core, Outcome};
use crate::supervisor::Observed;
use crate::tuning::Tuning;

/// Frame type of the calibrate command, for the acknowledgement sent when a calibration ends.
pub(crate) const T_CALIBRATE: u8 = 0x08;

impl Core {
    /// Why a change that needs a resting drone is refused now, if it is.
    fn not_idle(&self) -> Option<AckCode> {
        match self.supervisor.state() {
            State::Armed | State::Failsafe => Some(AckCode::Armed),
            State::MotorTest => Some(AckCode::Busy),
            State::Disarmed | State::Calibrating => None,
        }
    }

    fn param(&self, id: ParamId) -> Param {
        let trim = |axis: usize| Param {
            id,
            value: self.accel_trim_g[axis],
            min: -p::ACCEL_TRIM_MAX_G,
            max: p::ACCEL_TRIM_MAX_G,
        };
        match (self.tuning.get(id), Tuning::bounds(id)) {
            (Some(value), Some((min, max))) => Param { id, value, min, max },
            _ => trim((id as usize).saturating_sub(ParamId::AccelTrimX as usize).min(2)),
        }
    }

    fn set_param(&mut self, id: ParamId, value: f32) -> Outcome {
        if let Some(code) = self.not_idle() {
            return Outcome::Ack(code);
        }
        let ok = if Tuning::bounds(id).is_some() {
            let ok = self.tuning.set(id, value);
            self.cascade = Cascade::new(self.tuning.cascade());
            ok
        } else if value.abs() <= p::ACCEL_TRIM_MAX_G {
            let axis = (id as usize).saturating_sub(ParamId::AccelTrimX as usize).min(2);
            let mut trim = self.accel_trim_g;
            trim[axis] = value;
            self.set_trim(trim);
            true
        } else {
            false
        };
        if ok {
            Outcome::Param(self.param(id))
        } else {
            Outcome::Ack(AckCode::BadValue)
        }
    }

    fn calibrate(&mut self, seq: u16, what: u8) -> AckCode {
        if let Some(code) = self.not_idle() {
            return code;
        }
        if !self.observed.imu_ok {
            return AckCode::ImuFault;
        }
        match what {
            1 => {
                self.calibrator = GyroCalibrator::new();
                self.gyro_request = Some(seq);
                self.level = None;
            }
            2 if self.calibrator.bias().is_none() => return AckCode::Calibrating,
            2 => self.level = Some((LevelCalibrator::new(), seq)),
            _ => return AckCode::BadValue,
        }
        self.observed.calibrated = false;
        self.supervisor.uncalibrate();
        AckCode::Ok
    }

    /// Apply a command that arrived at `now_ms` with sequence number `seq`.
    pub fn command(&mut self, now_ms: u32, seq: u16, command: Command) -> Outcome {
        self.supervisor.note_frame(now_ms);
        let outcome = match command {
            Command::Calibrate { what } => Outcome::Ack(self.calibrate(seq, what)),
            Command::GetInfo => Outcome::Info(self.info()),
            Command::GetParam { id } => Outcome::Param(self.param(id)),
            Command::SetParam { id, value } => self.set_param(id, value),
            other => {
                let obs = Observed {
                    now_ms,
                    ..self.observed
                };
                if matches!(other, Command::Stop) {
                    self.level = None; // a stop also abandons a calibration in progress
                }
                match (other, self.supervisor.command(other, &obs)) {
                    // an accepted confirmation is answered with the token, to this sender only
                    (Command::PropsOff { confirmed: true }, Some(AckCode::Ok)) => Outcome::Token(Token {
                        command_seq: seq,
                        token: self.supervisor.token(),
                    }),
                    (_, answer) => answer.map_or(Outcome::Silent, Outcome::Ack),
                }
            }
        };
        if self.supervisor.is_disarmed() {
            // a stop takes effect before the next tick: whoever reads the duties now sees zeros
            self.duty_permille = [0; 4];
        }
        outcome
    }

    fn next_seq(&mut self) -> u16 {
        self.reply_seq = self.reply_seq.wrapping_add(1);
        self.reply_seq
    }

    /// Handle one frame (a UDP datagram, or a frame taken off the serial stream). Writes the
    /// answer, if any, into `reply` and returns its length (0: nothing to send). Damaged frames
    /// are counted and dropped.
    pub fn handle_frame(&mut self, now_ms: u32, frame: &[u8], reply: &mut [u8]) -> usize {
        let Ok((seq, command_type, command)) = decode_command(frame) else {
            self.bad_frames = self.bad_frames.wrapping_add(1);
            return 0;
        };
        let answer = match self.command(now_ms, seq, command) {
            Outcome::Silent => return 0,
            Outcome::Ack(code) => Reply::Ack(Ack {
                command_type,
                command_seq: seq,
                code,
            }),
            Outcome::Info(info) => Reply::Info(info),
            Outcome::Param(param) => Reply::Param(param),
            Outcome::Token(token) => Reply::Token(token),
        };
        let seq = self.next_seq();
        encode_reply(seq, &answer, reply)
    }

    /// The acknowledgement of a calibration that ended since the last call, if any: the board
    /// sends it to whoever it is talking to. Returns the frame length (0: nothing).
    pub fn poll_reply(&mut self, reply: &mut [u8]) -> usize {
        match self.pending.take() {
            Some(ack) => {
                let seq = self.next_seq();
                encode_reply(seq, &Reply::Ack(ack), reply)
            }
            None => 0,
        }
    }

    /// Sequence number for a telemetry frame.
    pub fn telemetry_seq(&mut self) -> u16 {
        self.next_seq()
    }
}
