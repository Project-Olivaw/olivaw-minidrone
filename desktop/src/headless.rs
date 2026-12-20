//! `--headless`: connect, listen for a few seconds, print what the drone said, and leave an
//! exit code. No window. It only pings and asks for the information frame and the parameters:
//! it never confirms the propellers, never spins a motor and never calibrates, so it is safe
//! to run from a script (and it sends STOP on the way out, which is always safe).

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use mini_proto::{FLAG_BATTERY_PRESENT, FLAG_GYRO_CALIBRATED, FLAG_IMU_OK, Info, Telemetry};

use crate::pump::{flush, pump};
use crate::record::Recorder;
use crate::session::{Link, Session};
use crate::transport::Transport;

/// What a headless run saw.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    /// What the link was.
    pub link: String,
    /// How long it listened, milliseconds.
    pub listened_ms: u64,
    /// Whether the drone was answering at the end.
    pub live: bool,
    /// Telemetry frames received.
    pub frames: u64,
    /// The information frame.
    pub info: Option<Info>,
    /// The last telemetry frame.
    pub telemetry: Option<Telemetry>,
    /// The loop rate measured from the status frames' tick counts.
    pub loop_hz: Option<f32>,
    /// Lines of firmware log text received.
    pub log_lines: usize,
    /// Why the link closed, if it did.
    pub closed: Option<String>,
}

impl Summary {
    /// Read the summary off a session at `now_ms`.
    pub fn of(session: &Session, link: String, now_ms: u64) -> Self {
        Self {
            link,
            listened_ms: now_ms,
            live: session.link(now_ms) == Link::Live,
            frames: session.frames,
            info: session.info,
            telemetry: session.telemetry,
            loop_hz: session.status.loop_hz(),
            log_lines: session.log.len(),
            closed: session.closed.clone(),
        }
    }

    /// True when a drone answered: telemetry is arriving, the information frame came, the link
    /// did not close. A silent IMU or a missing battery is reported but does not fail the run:
    /// those are for the pin check to judge.
    pub fn healthy(&self) -> bool {
        self.live && self.frames > 0 && self.info.is_some() && self.closed.is_none()
    }

    /// Telemetry frames a second, over the whole run.
    pub fn rate_hz(&self) -> f32 {
        if self.listened_ms == 0 {
            return 0.0;
        }
        self.frames as f32 * 1000.0 / self.listened_ms as f32
    }

    /// The summary as text, one fact a line.
    pub fn render(&self) -> String {
        let mut out = String::new();
        let yes_no = |b: bool| if b { "yes" } else { "no" };
        let _ = writeln!(out, "link:        {}", self.link);
        let _ = writeln!(
            out,
            "listened:    {:.1} s, {} telemetry frames ({:.1} a second), {} log lines",
            self.listened_ms as f32 / 1000.0,
            self.frames,
            self.rate_hz(),
            self.log_lines
        );
        match self.info {
            Some(i) => {
                let _ = writeln!(
                    out,
                    "firmware:    {}.{}.{}, protocol {}, board {}, IMU WHO_AM_I {:#04x}, loop {} Hz",
                    i.fw[0], i.fw[1], i.fw[2], i.proto, i.board, i.who_am_i, i.loop_hz
                );
                let _ = writeln!(
                    out,
                    "motor test:  at most {} permille for {} ms (not used by this run)",
                    i.motor_test_max_permille, i.motor_test_max_ms
                );
            }
            None => {
                let _ = writeln!(out, "firmware:    no information frame");
            }
        }
        match self.telemetry {
            Some(t) => {
                let _ = writeln!(out, "state:       {:?} (last disarm: {:?})", t.state, t.reason);
                let _ = writeln!(
                    out,
                    "imu:         answers {}, gyro calibrated {}",
                    yes_no(t.flags & FLAG_IMU_OK != 0),
                    yes_no(t.flags & FLAG_GYRO_CALIBRATED != 0)
                );
                if t.flags & FLAG_BATTERY_PRESENT == 0 {
                    let _ = writeln!(out, "battery:     not measured (USB only)");
                } else {
                    let _ = writeln!(out, "battery:     {} mV", t.vbat_mv);
                }
                let _ = writeln!(
                    out,
                    "attitude:    roll {:.1} pitch {:.1} yaw {:.1} deg",
                    f32::from(t.rpy_cdeg[0]) / 100.0,
                    f32::from(t.rpy_cdeg[1]) / 100.0,
                    f32::from(t.rpy_cdeg[2]) / 100.0
                );
                let _ = writeln!(out, "motors:      {:?} permille", t.duty_permille);
                let measured = self
                    .loop_hz
                    .map_or_else(|| "not measured".to_owned(), |hz| format!("{hz:.0} Hz measured"));
                let _ = writeln!(
                    out,
                    "timing:      loop {measured}, tick {} us, worst period {} us",
                    t.loop_us, t.period_us
                );
            }
            None => {
                let _ = writeln!(out, "telemetry:   none");
            }
        }
        if let Some(why) = &self.closed {
            let _ = writeln!(out, "closed:      {why}");
        }
        let _ = writeln!(
            out,
            "result:      {}",
            if self.healthy() {
                "a drone answered"
            } else {
                "NO DRONE ANSWERED"
            }
        );
        out
    }
}

/// Listen on `transport` for `listen` of wall time, then send STOP and return what was seen.
pub fn run(transport: &mut dyn Transport, listen: Duration, mut recorder: Option<&mut Recorder>) -> Summary {
    let started = Instant::now();
    let mut session = Session::new();
    session.telemetry_hz = transport.telemetry_hz();
    let now = |started: Instant| started.elapsed().as_millis() as u64;
    while started.elapsed() < listen && session.closed.is_none() {
        pump(transport, &mut session, recorder.as_deref_mut(), now(started));
        std::thread::sleep(Duration::from_millis(20));
    }
    let end_ms = now(started);
    let summary = Summary::of(&session, transport.describe(), end_ms);
    session.stop(end_ms);
    flush(Some(transport), &mut session, recorder.as_deref_mut(), end_ms);
    if let Some(r) = recorder {
        r.flush();
    }
    summary
}
