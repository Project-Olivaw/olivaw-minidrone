//! What the status frame adds to telemetry (protocol 2): the measured loop rate, from the tick
//! counts of two frames, and which motor a running test drives and for how much longer.

use mini_proto::{NO_MOTOR, Status};

/// Two status frames at least this far apart give a rate: closer ones are too coarse.
pub const RATE_WINDOW_MS: u32 = 500;

/// The newest status frame and the rate worked out from it and an older one.
#[derive(Debug, Clone, Copy, Default)]
pub struct StatusTrack {
    latest: Option<Status>,
    reference: Option<Status>,
    loop_hz: Option<f32>,
}

impl StatusTrack {
    /// Take in a status frame.
    pub fn push(&mut self, status: Status) {
        self.latest = Some(status);
        let Some(reference) = self.reference else {
            self.reference = Some(status);
            return;
        };
        if status.ms < reference.ms {
            // the drone's clock went back: it rebooted
            self.reference = Some(status);
            self.loop_hz = None;
            return;
        }
        let ms = status.ms - reference.ms;
        if ms >= RATE_WINDOW_MS {
            let ticks = status.ticks.wrapping_sub(reference.ticks);
            self.loop_hz = Some(ticks as f32 * 1000.0 / ms as f32);
            self.reference = Some(status);
        }
    }

    /// The measured mean loop rate, once two frames far enough apart arrived.
    pub fn loop_hz(&self) -> Option<f32> {
        self.loop_hz
    }

    /// The motor under test (0 = M1 .. 3 = M4) and the milliseconds left, when a test runs.
    pub fn test(&self) -> Option<(u8, u16)> {
        self.latest
            .filter(|s| s.test_motor != NO_MOTOR)
            .map(|s| (s.test_motor, s.test_left_ms))
    }

    /// The newest frame.
    pub fn latest(&self) -> Option<Status> {
        self.latest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(ms: u32, ticks: u32, test_motor: u8, test_left_ms: u16) -> Status {
        Status {
            ms,
            ticks,
            test_motor,
            test_left_ms,
        }
    }

    #[test]
    fn two_frames_far_enough_apart_give_the_mean_rate() {
        let mut t = StatusTrack::default();
        t.push(status(1000, 500_000, NO_MOTOR, 0));
        assert_eq!(t.loop_hz(), None);
        t.push(status(1040, 500_020, NO_MOTOR, 0));
        assert_eq!(t.loop_hz(), None, "40 ms is too short a window");
        t.push(status(1500, 500_250, NO_MOTOR, 0));
        assert_eq!(t.loop_hz(), Some(500.0));
        t.push(status(2500, 500_740, NO_MOTOR, 0));
        assert_eq!(t.loop_hz(), Some(490.0), "a slow second shows");
    }

    #[test]
    fn the_tick_counter_may_wrap_and_the_drone_may_reboot() {
        let mut t = StatusTrack::default();
        t.push(status(0, u32::MAX - 99, NO_MOTOR, 0));
        t.push(status(1000, 400, NO_MOTOR, 0));
        assert_eq!(t.loop_hz(), Some(500.0));
        t.push(status(20, 10, NO_MOTOR, 0));
        assert_eq!(
            t.loop_hz(),
            None,
            "a clock that went back starts the measurement again"
        );
    }

    #[test]
    fn a_running_test_names_its_motor_and_the_time_left() {
        let mut t = StatusTrack::default();
        assert_eq!(t.test(), None);
        t.push(status(100, 50, 2, 640));
        assert_eq!(t.test(), Some((2, 640)));
        t.push(status(140, 70, NO_MOTOR, 0));
        assert_eq!(t.test(), None);
        assert_eq!(t.latest().map(|s| s.ticks), Some(70));
    }
}
