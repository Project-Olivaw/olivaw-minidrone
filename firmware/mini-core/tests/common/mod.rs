//! A bench for the core: a clock, an IMU that says what the test wants, a battery, a ground station.
#![allow(
    clippy::pedantic,
    missing_docs,
    clippy::unwrap_used,
    clippy::expect_used,
    dead_code
)]

use mini_core::{AckCode, Command, Core, Inputs, Outcome, RawSample};
use mini_params as p;

pub const TICK_MS: u32 = 1000 / p::LOOP_HZ;

/// A body-frame reading: specific force in g, rate in rad/s.
#[derive(Debug, Clone, Copy)]
pub struct Body {
    pub accel_g: [f32; 3],
    pub gyro_rad_s: [f32; 3],
}

pub const LEVEL: Body = Body {
    accel_g: [0.0, 0.0, 1.0],
    gyro_rad_s: [0.0; 3],
};

/// What the chip would send for a body-frame reading: the inverse of the mounting rotation, in counts.
pub fn raw(b: Body) -> RawSample {
    let m = p::IMU_MOUNT;
    let to_chip = |v: [f32; 3], scale: f32| -> [i16; 3] {
        core::array::from_fn(|c| ((m[0][c] * v[0] + m[1][c] * v[1] + m[2][c] * v[2]) / scale).round() as i16)
    };
    RawSample {
        accel: to_chip(b.accel_g, p::ACCEL_G_PER_LSB),
        gyro: to_chip(b.gyro_rad_s, p::GYRO_RAD_S_PER_LSB),
        temp: 0,
    }
}

pub struct Bench {
    pub core: Core,
    pub now_ms: u32,
    pub imu: Option<Body>,
    pub vbat_mv: Option<u16>,
    /// Send a setpoint with this throttle every 20 ms, like a ground station.
    pub sticks: Option<u16>,
    seq: u16,
    /// The propellers-off token this ground station holds (0: none).
    pub token: u16,
}

impl Bench {
    pub fn new() -> Self {
        Self {
            core: Core::new(),
            now_ms: 0,
            imu: Some(LEVEL),
            vbat_mv: Some(3900),
            sticks: None,
            seq: 0,
            token: 0,
        }
    }

    /// Run for `ms`, returning the duties of every tick.
    pub fn run(&mut self, ms: u32) -> Vec<[u16; 4]> {
        let mut out = Vec::new();
        for _ in 0..ms / TICK_MS {
            self.now_ms += TICK_MS;
            if let Some(throttle) = self.sticks.filter(|_| self.now_ms.is_multiple_of(20)) {
                self.setpoint(throttle);
            }
            out.push(self.core.tick(&Inputs {
                now_ms: self.now_ms,
                imu: self.imu.map(raw),
                vbat_mv: self.vbat_mv,
            }));
        }
        out
    }

    pub fn setpoint(&mut self, throttle_permille: u16) {
        let c = Command::Setpoint {
            throttle_permille,
            roll_cdeg: 0,
            pitch_cdeg: 0,
            yaw_rate_ddps: 0,
        };
        assert_eq!(self.outcome(c), Outcome::Silent);
    }

    pub fn outcome(&mut self, command: Command) -> Outcome {
        self.seq = self.seq.wrapping_add(1);
        self.core.command(self.now_ms, self.seq, command)
    }

    /// Send a command that is answered with an acknowledgement.
    pub fn send(&mut self, command: Command) -> AckCode {
        match self.outcome(command) {
            Outcome::Ack(code) => code,
            other => panic!("expected an acknowledgement, got {other:?}"),
        }
    }

    /// The acknowledgement of a calibration that ended, if one is waiting.
    pub fn deferred(&mut self) -> Option<AckCode> {
        let mut buf = [0u8; mini_proto::MAX_FRAME];
        let n = self.core.poll_reply(&mut buf);
        if n == 0 {
            return None;
        }
        match mini_proto::decode_reply(&buf[..n]).unwrap().1 {
            mini_proto::Reply::Ack(a) => Some(a.code),
            other => panic!("{other:?}"),
        }
    }

    /// Gyro calibrated, disarmed, a ground station sending zero throttle.
    pub fn ready() -> Self {
        let mut b = Self::new();
        b.sticks = Some(0);
        b.run(p::GYRO_CALIBRATION_MS + 100);
        b
    }

    /// Calibrated, armed, flying at `throttle`.
    pub fn armed(throttle: u16) -> Self {
        let mut b = Self::ready();
        assert_eq!(b.send(Command::Arm), AckCode::Ok);
        b.sticks = Some(throttle);
        b.run(100);
        assert_eq!(b.core.state(), mini_core::State::Armed);
        b
    }

    /// Say "the propellers are off" and keep the token the drone answers with.
    pub fn confirm_props_off(&mut self) {
        match self.outcome(Command::PropsOff { confirmed: true }) {
            Outcome::Token(t) => {
                assert_ne!(t.token, 0, "zero is never a token");
                self.token = t.token;
            }
            other => panic!("expected a token, got {other:?}"),
        }
    }

    /// A motor test carrying this ground station's token.
    pub fn test(&mut self, motor: u8, duty_permille: u16, duration_ms: u16) -> AckCode {
        let token = self.token;
        self.send(test(token, motor, duty_permille, duration_ms))
    }
}

pub fn off(duties: &[[u16; 4]]) -> bool {
    duties.iter().all(|d| *d == [0; 4])
}

pub fn test(token: u16, motor: u8, duty_permille: u16, duration_ms: u16) -> Command {
    Command::MotorTest {
        motor,
        duty_permille,
        duration_ms,
        token,
    }
}
