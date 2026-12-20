//! One conversation with one drone, without a window or a port: what was received, what may be
//! sent, and the frames to send. Time is passed in, so every rule here is tested.

use std::collections::VecDeque;

use mini_proto::{
    AckCode, Command, FLAG_PROPS_OFF, Info, MAX_FRAME, Param, ParamId, Reply, State, Telemetry,
    encode_command,
};

use crate::history::Traces;
use crate::status::StatusTrack;
use crate::stop::{StopLatch, StopStatus};
use crate::transport::Event;
use crate::wizard::Snapshot;

/// A drone that sent nothing for this long is not there.
pub const LIVE_MS: u64 = 600;
/// A ping goes out this often so the drone keeps answering and the session stays open.
pub const PING_EVERY_MS: u64 = 400;
/// A motor test still running this long after its time is up gets a STOP from the app.
pub const OVERRUN_MARGIN_MS: u64 = 400;
const LOG_LINES: usize = 200;
const JOURNAL_ENTRIES: usize = 2000;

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
    /// Nobody ticked "propellers are off" in this session, or the drone does not hold it.
    PropsNotConfirmed,
    /// The drone is armed or in failsafe.
    NotDisarmed,
    /// More duty than the bench cap, or a motor that does not exist.
    OutOfRange,
    /// A STOP is still waiting for its acknowledgement.
    StopPending,
}

impl Refusal {
    /// For the status line.
    pub fn text(self) -> &'static str {
        match self {
            Self::NoLink => "no drone is answering",
            Self::PropsNotConfirmed => "tick \"propellers are off\" first",
            Self::NotDisarmed => "the drone is armed",
            Self::OutOfRange => "outside the bench limits",
            Self::StopPending => "a STOP is still waiting for the drone's answer",
        }
    }
}

/// The session.
#[derive(Debug)]
pub struct Session {
    seq: u16,
    outbox: Vec<Vec<u8>>,
    sent: VecDeque<(u16, Command)>,
    last_ping_ms: Option<u64>,
    last_rx_ms: Option<u64>,
    stop: StopLatch,
    props_ticked: bool,
    props_seen: bool,
    props_seq: Option<u16>,
    token: Option<u16>,
    test_deadline_ms: Option<u64>,
    journal: Vec<(&'static str, String)>,
    /// Telemetry frames a second on this link (25 over serial, 50 over UDP): sizes the windows
    /// the wizard judges.
    pub telemetry_hz: u32,
    /// The newest telemetry frame.
    pub telemetry: Option<Telemetry>,
    /// The status frames: measured loop rate, motor under test and time left.
    pub status: StatusTrack,
    /// What the drone said it is.
    pub info: Option<Info>,
    /// The gains and trims read so far, by id.
    pub params: [Option<Param>; 9],
    /// The plots.
    pub traces: Traces,
    /// Answers to commands, newest last: what was asked, what the drone said.
    pub acks: VecDeque<(&'static str, AckCode)>,
    /// Motors whose test the drone accepted since the wizard last asked (M1 to M4).
    pub spun: [bool; 4],
    /// True when the app had to stop a motor test that ran past its time.
    pub overrun: bool,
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

/// What a command is called in the window and in the event log.
pub fn command_name(command: &Command) -> &'static str {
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
            stop: StopLatch::new(),
            props_ticked: false,
            props_seen: false,
            props_seq: None,
            token: None,
            test_deadline_ms: None,
            journal: Vec::new(),
            telemetry_hz: mini_params::SERIAL_TELEMETRY_HZ,
            telemetry: None,
            status: StatusTrack::default(),
            info: None,
            params: [None; 9],
            traces: Traces::new(),
            acks: VecDeque::new(),
            spun: [false; 4],
            overrun: false,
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
            self.note("sent", format!("{command:?}"));
        }
        match command {
            Command::Ping => {}
            Command::Stop => self.stop.sent(self.seq),
            _ => {
                self.sent.push_back((self.seq, command));
                if self.sent.len() > 32 {
                    self.sent.pop_front();
                }
            }
        }
    }

    fn note(&mut self, kind: &'static str, text: String) {
        if self.journal.len() < JOURNAL_ENTRIES {
            self.journal.push((kind, text));
        }
    }

    /// What happened since the last call, for the recorder: `(kind, text)`, oldest first.
    /// Kinds: `sent`, `answer`, `info`, `log`, `safety`, `closed`.
    pub fn take_journal(&mut self) -> Vec<(&'static str, String)> {
        std::mem::take(&mut self.journal)
    }

    /// The frames to put on the wire now, oldest first.
    pub fn take_outbox(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.outbox)
    }

    /// STOP: motors off, whatever the state. Never refused, never gated. A burst goes out now
    /// and `tick` repeats it until the drone acknowledges (`stop.rs`).
    pub fn stop(&mut self, now_ms: u64) {
        self.test_deadline_ms = None;
        for _ in 0..self.stop.press(now_ms) {
            self.queue(Command::Stop);
        }
    }

    /// Where the last STOP is: pending or acknowledged.
    pub fn stop_status(&self) -> StopStatus {
        self.stop.status()
    }

    /// The person ticked (or cleared) "the propellers are off": tell the drone.
    pub fn set_props_off(&mut self, confirmed: bool) {
        self.props_ticked = confirmed;
        self.props_seen = false;
        self.token = None;
        self.queue(Command::PropsOff { confirmed });
        self.props_seq = confirmed.then_some(self.seq);
    }

    /// True when the drone holds a confirmation, whoever gave it. It does not say it is ours.
    pub fn drone_holds_props_off(&self) -> bool {
        self.telemetry.is_some_and(|t| t.flags & FLAG_PROPS_OFF != 0)
    }

    /// True when the box was ticked in this session, the drone answered that tick with a
    /// token, and it says a confirmation stands. A confirmation left in the drone by an
    /// earlier session or given by another ground station does not count: the app's own rule
    /// first, the drone's token (protocol 2) second.
    pub fn props_off_confirmed(&self) -> bool {
        self.props_ticked && self.token.is_some() && self.drone_holds_props_off()
    }

    fn drop_props(&mut self, why: &str) {
        (self.props_ticked, self.props_seen, self.token) = (false, false, None);
        self.note("safety", why.to_owned());
    }

    /// The largest duty the bench allows, thousandths: what the drone reported, never more
    /// than the one constant `mini_params::MOTOR_TEST_MAX_PERMILLE`.
    pub fn duty_cap_permille(&self) -> u16 {
        let ours = mini_params::MOTOR_TEST_MAX_PERMILLE;
        self.info.map_or(ours, |i| i.motor_test_max_permille.min(ours))
    }

    /// The longest test, milliseconds.
    pub fn duration_cap_ms(&self) -> u16 {
        let ours = mini_params::MOTOR_TEST_MAX_MS as u16;
        self.info.map_or(ours, |i| i.motor_test_max_ms.min(ours))
    }

    /// Why a motor test would not be sent now, if it would not (the window greys the buttons).
    pub fn motor_test_blocked(&self, now_ms: u64) -> Option<Refusal> {
        if self.link(now_ms) != Link::Live {
            return Some(Refusal::NoLink);
        }
        if self.stop.pending() {
            return Some(Refusal::StopPending);
        }
        if matches!(
            self.telemetry.map(|t| t.state),
            Some(State::Armed | State::Failsafe)
        ) {
            return Some(Refusal::NotDisarmed);
        }
        (!self.props_off_confirmed()).then_some(Refusal::PropsNotConfirmed)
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
        if let Some(refusal) = self.motor_test_blocked(now_ms) {
            return Err(refusal);
        }
        let Some(token) = self.token else {
            return Err(Refusal::PropsNotConfirmed);
        };
        if motor > 3 || duty_permille > self.duty_cap_permille() || duration_ms == 0 {
            return Err(Refusal::OutOfRange);
        }
        let duration_ms = duration_ms.min(self.duration_cap_ms());
        self.queue(Command::MotorTest {
            motor,
            duty_permille,
            duration_ms,
            token,
        });
        self.test_deadline_ms = Some(now_ms + u64::from(duration_ms) + OVERRUN_MARGIN_MS);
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
        let second = self.telemetry_hz.max(1) as usize;
        Snapshot {
            info: self.info,
            accel_mg: [0, 1, 2].map(|i| self.traces.accel_g[i].mean_last(second) * 1000.0),
            gyro_peak_ddps: [0, 1, 2].map(|i| self.traces.gyro_dps[i].peak_last(2 * second) * 10.0),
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

    /// Call every frame: repeats a pending STOP, stops a motor test that ran past its time,
    /// keeps the session open and asks for what is still unknown.
    pub fn tick(&mut self, now_ms: u64) {
        if self.stop.due(now_ms) {
            self.queue(Command::Stop);
        }
        if self.test_deadline_ms.is_some_and(|t| now_ms >= t) {
            self.test_deadline_ms = None;
            if self.telemetry.is_some_and(|t| t.state == State::MotorTest) {
                self.overrun = true;
                self.note("safety", "a motor test ran past its time: STOP sent".to_owned());
                self.stop(now_ms);
            }
        }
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

    fn on_telemetry(&mut self, t: Telemetry) {
        self.frames += 1;
        self.traces.push(&t);
        self.telemetry = Some(t);
        // the drone forgot the confirmation (silence, arming, reboot): the box is cleared, so
        // the person looks at the propellers again before the next test
        if t.flags & FLAG_PROPS_OFF != 0 {
            self.props_seen = self.props_ticked;
        } else if self.props_seen {
            self.drop_props("the drone dropped the propellers-off confirmation");
        }
    }

    /// Take in something the transport delivered.
    pub fn on_event(&mut self, now_ms: u64, event: Event) {
        match event {
            Event::Reply(reply) => {
                self.last_rx_ms = Some(now_ms);
                match reply {
                    Reply::Telemetry(t) => self.on_telemetry(t),
                    Reply::Ack(a) => {
                        if self.stop.acknowledge(now_ms, a.command_seq) {
                            self.push_ack("stop", a.code);
                            return;
                        }
                        let found = self.sent.iter().find(|(seq, _)| *seq == a.command_seq).copied();
                        if let Some((_, command)) = found {
                            match (command, a.code) {
                                (Command::MotorTest { motor, .. }, AckCode::Ok) => {
                                    self.spun[usize::from(motor.min(3))] = true;
                                }
                                (Command::MotorTest { .. }, AckCode::PropsNotConfirmed) => {
                                    self.drop_props("the drone refused our token: tick the box again");
                                }
                                _ => {}
                            }
                            self.push_ack(command_name(&command), a.code);
                        }
                    }
                    Reply::Info(i) => {
                        if self.info != Some(i) {
                            self.note("info", format!("{i:?}"));
                        }
                        self.info = Some(i);
                    }
                    Reply::Param(p) => self.params[p.id as usize] = Some(p),
                    Reply::Token(t) => {
                        // only the answer to this session's newest tick counts
                        if self.props_ticked && self.props_seq == Some(t.command_seq) {
                            self.token = Some(t.token);
                            self.push_ack("propellers off", AckCode::Ok);
                        }
                    }
                    Reply::Status(status) => self.status.push(status),
                }
            }
            Event::Log(line) => {
                self.note("log", line.clone());
                self.log.push_back(line);
                if self.log.len() > LOG_LINES {
                    self.log.pop_front();
                }
            }
            Event::Closed(why) => {
                self.note("closed", why.clone());
                self.closed = Some(why);
            }
        }
    }

    fn push_ack(&mut self, what: &'static str, code: AckCode) {
        // a burst of stops answers several times: one line is enough
        if what == "stop" && self.acks.back() == Some(&(what, code)) {
            return;
        }
        self.note("answer", format!("{what}: {code:?}"));
        self.acks.push_back((what, code));
        if self.acks.len() > 12 {
            self.acks.pop_front();
        }
    }
}
