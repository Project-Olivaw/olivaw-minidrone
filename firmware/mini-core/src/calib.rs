//! Calibrations done at rest: the gyro bias (at boot and on request) and the level trim.

use mini_params::{ACCEL_CALIBRATION_MS, ACCEL_TRIM_MAX_G, ARM_STILL_RAD_S, GYRO_CALIBRATION_MS, LOOP_HZ};

const GYRO_WINDOW: u32 = GYRO_CALIBRATION_MS * LOOP_HZ / 1000;
const LEVEL_WINDOW: u32 = ACCEL_CALIBRATION_MS * LOOP_HZ / 1000;
/// The accelerometer may wander this much during a level calibration, g.
const LEVEL_QUIET_G: f32 = 0.08;

/// Mean and spread of a stream of three-axis samples.
#[derive(Debug, Clone, Copy)]
struct Window {
    sum: [f32; 3],
    lo: [f32; 3],
    hi: [f32; 3],
    count: u32,
}

impl Window {
    const fn new() -> Self {
        Self {
            sum: [0.0; 3],
            lo: [f32::MAX; 3],
            hi: [f32::MIN; 3],
            count: 0,
        }
    }

    fn add(&mut self, v: [f32; 3]) {
        for i in 0..3 {
            self.sum[i] += v[i];
            self.lo[i] = self.lo[i].min(v[i]);
            self.hi[i] = self.hi[i].max(v[i]);
        }
        self.count += 1;
    }

    fn spread(&self) -> f32 {
        (0..3).map(|i| self.hi[i] - self.lo[i]).fold(0.0, f32::max)
    }

    fn mean(&self) -> [f32; 3] {
        self.sum.map(|s| s / self.count.max(1) as f32)
    }
}

/// Collects gyro samples until a whole window is still.
#[derive(Debug, Clone, Copy)]
pub struct GyroCalibrator {
    window: Window,
    bias: Option<[f32; 3]>,
}

impl Default for GyroCalibrator {
    fn default() -> Self {
        Self::new()
    }
}

impl GyroCalibrator {
    /// Nothing collected.
    pub const fn new() -> Self {
        Self {
            window: Window::new(),
            bias: None,
        }
    }

    /// Add a sample (rad/s). The window restarts if the drone moved.
    pub fn add(&mut self, gyro_rad_s: [f32; 3]) {
        if self.bias.is_some() {
            return;
        }
        self.window.add(gyro_rad_s);
        if self.window.spread() > ARM_STILL_RAD_S {
            self.window = Window::new();
        } else if self.window.count >= GYRO_WINDOW {
            self.bias = Some(self.window.mean());
        }
    }

    /// The bias, once a still window was seen.
    pub const fn bias(&self) -> Option<[f32; 3]> {
        self.bias
    }
}

/// How a level calibration ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LevelResult {
    /// The trim to subtract from every accelerometer sample, g.
    Trim([f32; 3]),
    /// The drone moved while it was measured.
    Moved,
    /// The trim would be larger than allowed: the drone was not lying level.
    NotLevel,
}

/// Averages the accelerometer over a window: what it reads minus (0, 0, 1) is the level trim.
/// It is fed samples without any trim applied, so its result replaces the trim in force.
#[derive(Debug, Clone, Copy)]
pub struct LevelCalibrator {
    window: Window,
    gyro: Window,
}

impl Default for LevelCalibrator {
    fn default() -> Self {
        Self::new()
    }
}

impl LevelCalibrator {
    /// Nothing collected.
    pub const fn new() -> Self {
        Self {
            window: Window::new(),
            gyro: Window::new(),
        }
    }

    /// Add one sample: untrimmed acceleration in g and the rate in rad/s. `Some` when done.
    pub fn add(&mut self, accel_g: [f32; 3], gyro_rad_s: [f32; 3]) -> Option<LevelResult> {
        self.window.add(accel_g);
        self.gyro.add(gyro_rad_s);
        if self.window.spread() > LEVEL_QUIET_G || self.gyro.spread() > ARM_STILL_RAD_S {
            return Some(LevelResult::Moved);
        }
        if self.window.count < LEVEL_WINDOW {
            return None;
        }
        let m = self.window.mean();
        let trim = [m[0], m[1], m[2] - 1.0];
        if trim.iter().any(|t| t.abs() > ACCEL_TRIM_MAX_G) {
            return Some(LevelResult::NotLevel);
        }
        Some(LevelResult::Trim(trim))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_window_gives_the_mean() {
        let mut c = GyroCalibrator::new();
        for k in 0..GYRO_WINDOW {
            assert!(c.bias().is_none());
            c.add([0.02 + 0.001 * (k % 2) as f32, -0.01, 0.0]);
        }
        let b = c.bias().unwrap();
        assert!((b[0] - 0.0205).abs() < 1e-4 && (b[1] + 0.01).abs() < 1e-6);
    }

    #[test]
    fn motion_restarts_the_window() {
        let mut c = GyroCalibrator::new();
        for _ in 0..GYRO_WINDOW - 1 {
            c.add([0.0; 3]);
        }
        c.add([1.0, 0.0, 0.0]); // picked up
        assert!(c.bias().is_none());
        for _ in 0..GYRO_WINDOW {
            c.add([0.0; 3]);
        }
        assert_eq!(c.bias(), Some([0.0; 3]));
    }

    fn level(accel: [f32; 3]) -> LevelResult {
        let mut c = LevelCalibrator::new();
        loop {
            if let Some(r) = c.add(accel, [0.0; 3]) {
                return r;
            }
        }
    }

    #[test]
    fn the_level_trim_is_what_the_accelerometer_reads_minus_one_g_up() {
        let LevelResult::Trim(t) = level([0.03, -0.02, 1.04]) else {
            panic!("no trim")
        };
        assert!((t[0] - 0.03).abs() < 1e-4 && (t[1] + 0.02).abs() < 1e-4 && (t[2] - 0.04).abs() < 1e-4);
    }

    #[test]
    fn a_tilted_or_moving_drone_is_refused() {
        // 12 degrees of tilt reads 0.21 g sideways
        assert_eq!(level([0.21, 0.0, 0.98]), LevelResult::NotLevel);
        assert_eq!(level([0.0, 0.0, -1.0]), LevelResult::NotLevel, "upside down");
        let mut c = LevelCalibrator::new();
        assert_eq!(c.add([0.0, 0.0, 1.0], [0.0; 3]), None);
        assert_eq!(c.add([0.2, 0.0, 1.0], [0.0; 3]), Some(LevelResult::Moved));
        let mut c = LevelCalibrator::new();
        assert_eq!(c.add([0.0, 0.0, 1.0], [0.0; 3]), None);
        assert_eq!(c.add([0.0, 0.0, 1.0], [0.5, 0.0, 0.0]), Some(LevelResult::Moved));
    }
}
