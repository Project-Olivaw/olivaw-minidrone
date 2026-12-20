//! One conversation with one drone, without a window or a port: what was received, what may be
//! sent, and the frames to send. Time is passed in, so every rule here is tested.

use std::collections::VecDeque;

use mini_proto::{
    AckCode, Command, FLAG_PROPS_OFF, Info, MAX_FRAME, Param, ParamId, Reply, State, Telemetry,
    encode_command,
};

use crate::history::Trace;
use crate::transport::Event;
use crate::wizard::Snapshot;

/// Samples kept per plot: 12 s at 25 Hz.
pub const TRACE_LEN: usize = 300;
/// A drone that sent nothing for this long is not there.
pub const LIVE_MS: u64 = 600;
/// A ping goes out this often so the drone keeps answering and the session stays open.
pub const PING_EVERY_MS: u64 = 400;
const LOG_LINES: usize = 200;

/// Whether the drone is answering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// Nothing received yet.
    Waiting,
    /// Telemetry is arriving.
    Live,
    /// It was arriving and stopped.
    Lost,
}

/// Why the app itself will not send a motor test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// No telemetry: there is nobody to talk to.
    NoLink,
    /// The drone has not confirmed "propellers are off" for this session.
    PropsNotConfirmed,
    /// The drone is armed or in failsafe.
    NotDisarmed,
    /// More duty than the bench cap, or a motor that does not exist.
    OutOfRange,
}

impl Refusal {
    /// For the status line.
    pub fn text(self) -> &'static str {
        match self {
            Self::NoLink => "no drone is answering",
            Self::PropsNotConfirmed => "tick \"propellers are off\" first",
            Self::NotDisarmed => "the drone is not disarmed",
            Self::OutOfRange => "outside the bench limits",
        }
    }
}

/// The plots.
#[derive(Debug, Clone)]
pub struct Traces {
    /// Roll, pitch, yaw, degrees.
    pub rpy_deg: [Trace; 3],
    /// Body rates, degrees per second.
    pub gyro_dps: [Trace; 3],
    /// Specific force, g.
    pub accel_g: [Trace; 3],
    /// Battery, volt.
    pub vbat_v: Trace,
    /// Motor duty, percent.
    pub duty_pct: [Trace; 4],
    /// Control tick duration, microseconds.
    pub loop_us: Trace,
}

impl Traces {
    fn new() -> Self {
        let t = || Trace::new(TRACE_LEN);
        Self {
            rpy_deg: [t(), t(), t()],
            gyro_dps: [t(), t(), t()],
            accel_g: [t(), t(), t()],
            vbat_v: t(),
            duty_pct: [t(), t(), t(), t()],
            loop_us: t(),
        }
    }

    fn push(&mut self, t: &Telemetry) {
        for i in 0..3 {
            self.rpy_deg[i].push(f32::from(t.rpy_cdeg[i]) / 100.0);
            self.gyro_dps[i].push(f32::from(t.gyro_ddps[i]) / 10.0);
            self.accel_g[i].push(f32::from(t.accel_mg[i]) / 1000.0);
        }
        for i in 0..4 {
            self.duty_pct[i].push(f32::from(t.duty_permille[i]) / 10.0);
        }
        self.vbat_v.push(f32::from(t.vbat_mv) / 1000.0);
        self.loop_us.push(f32::from(t.loop_us));
    }
}

/// The session.
#[derive(Debug)]
pub struct Session {
    seq: u16,
    outbox: Vec<Vec<u8>>,
    sent: VecDeque<(u16, &'static str)>,
    last_ping_ms: Option<u64>,
    last_rx_ms: Option<u64>,
    /// The newest telemetry frame.
    pub telemetry: Option<Telemetry>,
    /// What the drone said it is.
    pub info: Option<Info>,
    /// The gains and trims read so far, by id.
    pub params: [Option<Param>; 9],
    /// The plots.
    pub traces: Traces,
    /// Answers to commands, newest last: what was asked, what the drone said.
    pub acks: VecDeque<(&'static str, AckCode)>,
    /// The firmware's log text, newest last.
    pub log: VecDeque<String>,
    /// Telemetry frames received.
    pub frames: u64,
    /// Why the transport closed, if it did.
    pub closed: Option<String>,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

fn name(command: &Command) -> &'static str {
    match command {
        Command::Setpoint { .. } => "setpoint",
        Command::Arm => "arm",
        Command::Stop => "stop",
        Command::MotorTest { .. } => "motor test",
        Command::ThrottleCap { .. } => "throttle cap",
        Command::Ping => "ping",
        Command::PropsOff { confirmed: true } => "propellers off",
        Command::PropsOff { confirmed: false } => "propellers not confirmed",
        Command::Calibrate { what: 1 } => "gyro calibration",
        Command::Calibrate { .. } => "level calibration",
        Command::GetInfo => "info",
        Command::SetParam { .. } => "set parameter",
        Command::GetParam { .. } => "get parameter",
    }
}

impl Session {
    /// Nothing received, nothing to send.
    pub fn new() -> Self {
        Self {
            seq: 0,
            outbox: Vec::new(),
            sent: VecDeque::new(),
            last_ping_ms: None,
            last_rx_ms: None,
            telemetry: None,
            info: None,
            params: [None; 9],
            traces: Traces::new(),
            acks: VecDeque::new(),
            log: VecDeque::new(),
            frames: 0,
            closed: None,
        }
    }

    fn queue(&mut self, command: Command) {
        self.seq = self.seq.wrapping_add(1);
        let mut frame = [0u8; MAX_FRAME];
        let n = encode_command(self.seq, &command, &mut frame);
        self.outbox.push(frame[..n].to_vec());
        if !matches!(command, Command::Ping) {
            self.sent.push_back((self.seq, name(&command)));
            if self.sent.len() > 32 {
                self.sent.pop_front();
            }
        }
    }

    /// The frames to put on the wire now, oldest first.
    pub fn take_outbox(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.outbox)
    }

    /// STOP: motors off, whatever the state. Sent three times: a serial line can drop a byte.
    /// Never refused, never gated.
    pub fn stop(&mut self) {
        for _ in 0..3 {
            self.queue(Command::Stop);
        }
    }

    /// Tell the drone the propellers are off (or take it back).
    pub fn set_props_off(&mut self, confirmed: bool) {
        self.queue(Command::PropsOff { confirmed });
    }

    /// True once the drone itself says the confirmation stands.
    pub fn props_off_confirmed(&self) -> bool {
        self.telemetry.is_some_and(|t| t.flags & FLAG_PROPS_OFF != 0)
    }

    /// The largest duty the bench allows, thousandths: what the drone reported, never more
    /// than this app's own constant.
    pub fn duty_cap_permille(&self) -> u16 {
        let ours = mini_params::MOTOR_TEST_MAX_PERMILLE;
        self.info.map_or(ours, |i| i.motor_test_max_permille.min(ours))
    }

    /// The longest test, milliseconds.
    pub fn duration_cap_ms(&self) -> u16 {
        let ours = mini_params::MOTOR_TEST_MAX_MS as u16;
        self.info.map_or(ours, |i| i.motor_test_max_ms.min(ours))
    }

    /// Spin one motor (0 = M1 ... 3 = M4). The drone checks everything again; this refuses
    /// early so the window can say why.
    pub fn motor_test(
        &mut self,
        now_ms: u64,
        motor: u8,
        duty_permille: u16,
        duration_ms: u16,
    ) -> Result<(), Refusal> {
        if self.link(now_ms) != Link::Live {
            return Err(Refusal::NoLink);
        }
        if matches!(
            self.telemetry.map(|t| t.state),
            Some(State::Armed | State::Failsafe)
        ) {
            return Err(Refusal::NotDisarmed);
        }
        if !self.props_off_confirmed() {
            return Err(Refusal::PropsNotConfirmed);
        }
        if motor > 3 || duty_permille > self.duty_cap_permille() || duration_ms == 0 {
            return Err(Refusal::OutOfRange);
        }
        self.queue(Command::MotorTest {
            motor,
            duty_permille,
            duration_ms: duration_ms.min(self.duration_cap_ms()),
        });
        Ok(())
    }

    /// Start a gyro (1) or level (2) calibration.
    pub fn calibrate(&mut self, what: u8) {
        self.queue(Command::Calibrate { what });
    }

    /// Ask for a gain or a trim.
    pub fn get_param(&mut self, id: ParamId) {
        self.queue(Command::GetParam { id });
    }

    /// Change a gain or a trim (the drone refuses outside its band, or when not at rest).
    pub fn set_param(&mut self, id: ParamId, value: f32) {
        self.queue(Command::SetParam { id, value });
    }

    /// Ask for every gain and trim.
    pub fn refresh_params(&mut self) {
        for id in ParamId::ALL {
            self.get_param(id);
        }
    }

    /// What the wizard judges: the mean acceleration over the last second and the largest
    /// rates over the last two.
    pub fn snapshot(&self) -> Snapshot {
        let t = self.telemetry;
        Snapshot {
            info: self.info,
            accel_mg: [0, 1, 2].map(|i| self.traces.accel_g[i].mean_last(25) * 1000.0),
            gyro_peak_ddps: [0, 1, 2].map(|i| self.traces.gyro_dps[i].peak_last(50) * 10.0),
            vbat_mv: t.map_or(0, |t| t.vbat_mv),
            flags: t.map_or(0, |t| t.flags),
        }
    }

    /// Whether the drone is answering.
    pub fn link(&self, now_ms: u64) -> Link {
        match self.last_rx_ms {
            None => Link::Waiting,
            Some(t) if now_ms.saturating_sub(t) <= LIVE_MS => Link::Live,
            Some(_) => Link::Lost,
        }
    }

    /// Call every frame: keeps the session open and asks for what is still unknown.
    pub fn tick(&mut self, now_ms: u64) {
        if self
            .last_ping_ms
            .is_none_or(|t| now_ms.saturating_sub(t) >= PING_EVERY_MS)
        {
            self.last_ping_ms = Some(now_ms);
            self.queue(Command::Ping);
            if self.link(now_ms) == Link::Live {
                if self.info.is_none() {
                    self.queue(Command::GetInfo);
                } else if self.params.iter().any(Option::is_none) {
                    self.refresh_params();
                }
            }
        }
    }

    /// Take in something the transport delivered.
    pub fn on_event(&mut self, now_ms: u64, event: Event) {
        match event {
            Event::Reply(reply) => {
                self.last_rx_ms = Some(now_ms);
                match reply {
                    Reply::Telemetry(t) => {
                        self.frames += 1;
                        self.traces.push(&t);
                        self.telemetry = Some(t);
                    }
                    Reply::Ack(a) => {
                        let what = self
                            .sent
                            .iter()
                            .find(|(seq, _)| *seq == a.command_seq)
                            .map(|(_, n)| *n);
                        if let Some(what) = what {
                            self.acks.push_back((what, a.code));
                            if self.acks.len() > 12 {
                                self.acks.pop_front();
                            }
                        }
                    }
                    Reply::Info(i) => self.info = Some(i),
                    Reply::Param(p) => self.params[p.id as usize] = Some(p),
                }
            }
            Event::Log(line) => {
                self.log.push_back(line);
                if self.log.len() > LOG_LINES {
                    self.log.pop_front();
                }
            }
            Event::Closed(why) => self.closed = Some(why),
        }
    }
}
