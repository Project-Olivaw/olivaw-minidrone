//! `--simulate`: a drone lying on the bench, inside this process. It is the firmware's own core
//! (`mini-core`) ticking at 500 Hz, fed by a small model of the board: an IMU that reads
//! gravity through whatever tilt the sliders set, a battery that sags a little when a motor
//! runs, and the serial framing the real board uses. Nothing here stands in for a measurement.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use mini_core::{Core, Inputs, RawSample};
use mini_params as p;
use mini_proto::{MAX_FRAME, Reply, encode_reply, stream};

use super::{Event, Splitter, Transport};

/// What the person at the simulated bench can do to the simulated drone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bench {
    /// Roll of the drone as it is held, degrees (left side up positive).
    pub roll_deg: f32,
    /// Pitch, degrees (nose down positive).
    pub pitch_deg: f32,
    /// Yaw rate it is being turned at, degrees per second (counter-clockwise positive).
    pub yaw_rate_dps: f32,
    /// A battery is plugged in.
    pub battery: bool,
    /// The IMU module answers.
    pub imu: bool,
    /// Build fault: the IMU module was soldered a quarter turn round.
    pub imu_turned: bool,
}

impl Default for Bench {
    fn default() -> Self {
        Self {
            roll_deg: 0.0,
            pitch_deg: 0.0,
            yaw_rate_dps: 0.0,
            battery: true,
            imu: true,
            imu_turned: false,
        }
    }
}

/// Shared with the window, which shows sliders for it.
pub type SharedBench = Arc<Mutex<Bench>>;

/// The chip's counts for a body-frame reading: the inverse of the mounting rotation.
fn to_chip(body: [f32; 3], scale: f32, turned: bool) -> [i16; 3] {
    let m = p::IMU_MOUNT;
    let chip: [f32; 3] = if turned {
        body // the module's axes sit on the body's: what a wrongly turned module would send
    } else {
        core::array::from_fn(|c| m[0][c] * body[0] + m[1][c] * body[1] + m[2][c] * body[2])
    };
    chip.map(|v| (v / scale).round().clamp(-32768.0, 32767.0) as i16)
}

/// The simulated drone.
pub struct SimulatedDrone {
    core: Core,
    bench: SharedBench,
    started: Instant,
    now_ms: u32,
    last_roll_pitch: (f32, f32),
    noise: u32,
    splitter: Splitter,
    wire: Vec<u8>,
    session_until_ms: u32,
}

impl SimulatedDrone {
    /// A drone that just booted on the bench.
    pub fn new(bench: SharedBench) -> Self {
        let mut core = Core::new();
        core.set_identity(0x70, 255);
        let mut wire = Vec::new();
        wire.extend_from_slice(
            b"INFO - olivaw-minidrone (simulated: mini-core in this process, no hardware)\r\n",
        );
        wire.extend_from_slice(b"INFO - PROPELLERS OFF for every bench test.\r\n");
        wire.extend_from_slice(b"INFO - imu: MPU6500 (WHO_AM_I 0x70) on SPI\r\n");
        Self {
            core,
            bench,
            started: Instant::now(),
            now_ms: 0,
            last_roll_pitch: (0.0, 0.0),
            noise: 0x1234_5678,
            splitter: Splitter::new(),
            wire,
            session_until_ms: 0,
        }
    }

    fn jitter(&mut self) -> f32 {
        // a small linear congruential generator: uniform in -1..1
        self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.noise >> 8) as f32 / 8_388_608.0 - 1.0
    }

    fn tick(&mut self) {
        self.now_ms += 1000 / p::LOOP_HZ;
        let bench = self.bench.lock().map_or_else(|e| *e.into_inner(), |b| *b);
        let (roll, pitch) = (bench.roll_deg.to_radians(), bench.pitch_deg.to_radians());
        // "up" seen from the body, and the rates that moving the sliders implies
        let up = [-pitch.sin(), roll.sin() * pitch.cos(), roll.cos() * pitch.cos()];
        let rate = [
            (roll - self.last_roll_pitch.0) / p::DT_S,
            (pitch - self.last_roll_pitch.1) / p::DT_S,
            bench.yaw_rate_dps.to_radians(),
        ];
        self.last_roll_pitch = (roll, pitch);
        let spinning = self
            .core
            .duty_permille()
            .iter()
            .map(|&d| f32::from(d))
            .sum::<f32>()
            / 1000.0;
        let shake = 0.004 + 0.02 * spinning;
        let accel = up.map(|v| v + shake * self.jitter());
        let bias = [0.012, -0.008, 0.005];
        let gyro = core::array::from_fn(|i| bias[i] + rate[i] + 0.002 * self.jitter());
        let imu = bench.imu.then(|| RawSample {
            accel: to_chip(accel, p::ACCEL_G_PER_LSB, bench.imu_turned),
            gyro: to_chip(gyro, p::GYRO_RAD_S_PER_LSB, bench.imu_turned),
            temp: 0,
        });
        let vbat_mv = bench
            .battery
            .then(|| (3900.0 - 120.0 * spinning + 4.0 * self.jitter()) as u16);
        self.core.tick(&Inputs {
            now_ms: self.now_ms,
            imu,
            vbat_mv,
        });
        self.core.set_timing_us(140, 2000);

        let every = p::LOOP_HZ / p::SERIAL_TELEMETRY_HZ;
        if (self.now_ms / (1000 / p::LOOP_HZ)).is_multiple_of(every) && self.now_ms < self.session_until_ms {
            let mut frame = [0u8; MAX_FRAME];
            let n = self.core.poll_reply(&mut frame);
            self.emit(&frame[..n]);
            let seq = self.core.telemetry_seq();
            let n = encode_reply(seq, &Reply::Telemetry(self.core.telemetry()), &mut frame);
            self.emit(&frame[..n]);
            let seq = self.core.telemetry_seq();
            let n = encode_reply(seq, &Reply::Status(self.core.status()), &mut frame);
            self.emit(&frame[..n]);
        }
    }

    fn emit(&mut self, frame: &[u8]) {
        if frame.is_empty() {
            return;
        }
        let mut wire = [0u8; MAX_FRAME + 4];
        let n = stream::encode(frame, &mut wire);
        self.wire.extend_from_slice(&wire[..n]);
    }

    /// Advance the simulated clock by `ms` (the window uses wall time; tests call this).
    pub fn advance(&mut self, ms: u32) {
        for _ in 0..ms / (1000 / p::LOOP_HZ) {
            self.tick();
        }
    }

    /// What the drone put on the wire since the last call, as events (tests; the window uses `poll`).
    pub fn poll_wire(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        let wire = std::mem::take(&mut self.wire);
        self.splitter.feed(&wire, &mut out);
        out
    }

    /// The duties the simulated motors are getting, M1 to M4.
    pub fn duty_permille(&self) -> [u16; 4] {
        self.core.duty_permille()
    }
}

impl Transport for SimulatedDrone {
    fn send(&mut self, frame: &[u8]) {
        let mut reply = [0u8; MAX_FRAME];
        let bad = self.core.bad_frames();
        let n = self.core.handle_frame(self.now_ms, frame, &mut reply);
        if self.core.bad_frames() == bad {
            self.session_until_ms = self.now_ms + p::SESSION_TIMEOUT_MS;
        }
        self.emit(&reply[..n]);
    }

    fn poll(&mut self) -> Vec<Event> {
        let wall_ms = self.started.elapsed().as_millis() as u32;
        let behind = wall_ms.saturating_sub(self.now_ms).min(250); // after a stall, do not replay it all
        self.advance(behind);
        if wall_ms > self.now_ms + 250 {
            self.started += std::time::Duration::from_millis(u64::from(wall_ms - self.now_ms));
        }
        self.poll_wire()
    }

    fn describe(&self) -> String {
        "simulated drone (no hardware)".to_owned()
    }
}
