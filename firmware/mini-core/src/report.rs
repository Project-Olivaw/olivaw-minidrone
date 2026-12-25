//! What the core tells the ground station: telemetry and the information frame.

use mini_params as p;
use mini_proto::{
    FLAG_BATTERY_LOW, FLAG_BATTERY_PRESENT, FLAG_GYRO_CALIBRATED, FLAG_IMU_OK, FLAG_LEVEL_CALIBRATED,
    FLAG_LINK, FLAG_PROPS_OFF, FLAG_SATURATED, Info, NO_MOTOR, PROTO_VERSION, Status, Telemetry,
};

use crate::config::FW_VERSION;
use crate::core::Core;

fn flag(on: bool, bit: u8) -> u8 {
    if on { bit } else { 0 }
}

fn clamp_i16(v: f32) -> i16 {
    v.clamp(-32_000.0, 32_000.0) as i16
}

impl Core {
    /// Record how long the last tick took and the longest gap between two ticks since the last
    /// telemetry frame, microseconds (shown in telemetry).
    pub fn set_timing_us(&mut self, loop_us: u32, period_us: u32) {
        let cap = |v: u32| v.min(u32::from(u16::MAX)) as u16;
        self.timing_us = (cap(loop_us), cap(period_us));
    }

    /// Record what the board found: the IMU's WHO_AM_I (0: none) and the board code
    /// (0: ESP32 DevKit V1 on the XW_Z1 V2.0, 255: simulated).
    pub fn set_identity(&mut self, who_am_i: u8, board: u8) {
        self.who_am_i = who_am_i;
        self.board = board;
    }

    /// The information frame.
    pub fn info(&self) -> Info {
        Info {
            proto: PROTO_VERSION,
            fw: FW_VERSION,
            board: self.board,
            who_am_i: self.who_am_i,
            motor_test_max_permille: p::MOTOR_TEST_MAX_PERMILLE,
            motor_test_max_ms: p::MOTOR_TEST_MAX_MS as u16,
            loop_hz: p::LOOP_HZ as u16,
        }
    }

    /// The frame that follows every telemetry frame: the tick count (two of them give the
    /// measured mean loop rate) and the progress of a motor test.
    pub fn status(&self) -> Status {
        let now_ms = self.observed.now_ms;
        let (test_motor, test_left_ms) = self.supervisor.test_status(now_ms).unwrap_or((NO_MOTOR, 0));
        Status {
            ms: now_ms,
            ticks: self.ticks,
            test_motor,
            test_left_ms,
        }
    }

    /// A telemetry snapshot.
    pub fn telemetry(&self) -> Telemetry {
        let o = &self.observed;
        let rpy = self.estimator.attitude().to_euler();
        let low = o.vbat_mv.is_some_and(|v| v < self.supervisor.battery_limit_mv());
        let flags = flag(self.saturated, FLAG_SATURATED)
            | flag(self.supervisor.link_alive(o.now_ms), FLAG_LINK)
            | flag(o.imu_ok, FLAG_IMU_OK)
            | flag(low, FLAG_BATTERY_LOW)
            | flag(self.supervisor.props_off(), FLAG_PROPS_OFF)
            | flag(self.calibrator.bias().is_some(), FLAG_GYRO_CALIBRATED)
            | flag(self.level_done, FLAG_LEVEL_CALIBRATED)
            | flag(o.vbat_mv.is_some(), FLAG_BATTERY_PRESENT);
        Telemetry {
            ms: o.now_ms,
            state: self.supervisor.state(),
            reason: self.supervisor.reason(),
            flags,
            rpy_cdeg: rpy.map(|a| clamp_i16(a.to_degrees() * 100.0)),
            gyro_ddps: self.gyro_rad_s.map(|g| clamp_i16(g.to_degrees() * 10.0)),
            accel_mg: self.accel_g.map(|a| clamp_i16(a * 1000.0)),
            raw_gyro: self.raw.gyro,
            raw_accel: self.raw.accel,
            duty_permille: self.duty_permille,
            vbat_mv: o.vbat_mv.unwrap_or(0),
            throttle_cap_permille: self.supervisor.throttle_cap_permille(),
            loop_us: self.timing_us.0,
            period_us: self.timing_us.1,
        }
    }
}
