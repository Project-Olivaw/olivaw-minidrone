//! Fixed-length traces of the telemetry values, for the small plots and the wizard.

use std::collections::VecDeque;

use mini_proto::Telemetry;

/// Samples kept per plot: 12 s at the serial telemetry rate.
pub const TRACE_LEN: usize = 300;

/// The last `capacity` samples of one signal.
#[derive(Debug, Clone)]
pub struct Trace {
    samples: VecDeque<f32>,
    capacity: usize,
}

impl Trace {
    /// An empty trace.
    pub fn new(capacity: usize) -> Self {
        Self {
            samples: VecDeque::with_capacity(capacity),
            capacity: capacity.max(2),
        }
    }

    /// Add a sample, dropping the oldest when full.
    pub fn push(&mut self, v: f32) {
        if self.samples.len() == self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(v);
    }

    /// Forget everything.
    pub fn clear(&mut self) {
        self.samples.clear();
    }

    /// Oldest first.
    pub fn iter(&self) -> impl Iterator<Item = f32> + '_ {
        self.samples.iter().copied()
    }

    /// Number of samples held.
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// True when nothing was pushed yet.
    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// The newest sample.
    pub fn last(&self) -> Option<f32> {
        self.samples.back().copied()
    }

    /// Mean of the newest `n` samples (0 when empty).
    pub fn mean_last(&self, n: usize) -> f32 {
        let take = n.min(self.samples.len());
        if take == 0 {
            return 0.0;
        }
        self.samples.iter().rev().take(take).sum::<f32>() / take as f32
    }

    /// The sample of largest magnitude among the newest `n`, with its sign (0 when empty).
    pub fn peak_last(&self, n: usize) -> f32 {
        self.samples
            .iter()
            .rev()
            .take(n)
            .fold(0.0, |peak: f32, &v| if v.abs() > peak.abs() { v } else { peak })
    }

    /// Smallest and largest sample, widened to at least `min_span` around their middle so a
    /// flat signal does not fill the plot with noise.
    pub fn range(&self, min_span: f32) -> (f32, f32) {
        let lo = self.iter().fold(f32::INFINITY, f32::min);
        let hi = self.iter().fold(f32::NEG_INFINITY, f32::max);
        if !lo.is_finite() || !hi.is_finite() {
            return (-min_span / 2.0, min_span / 2.0);
        }
        if hi - lo >= min_span {
            return (lo, hi);
        }
        let mid = f32::midpoint(lo, hi);
        (mid - min_span / 2.0, mid + min_span / 2.0)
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

impl Default for Traces {
    fn default() -> Self {
        Self::new()
    }
}

impl Traces {
    /// Empty plots.
    pub fn new() -> Self {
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

    /// Add one telemetry frame to every plot.
    pub fn push(&mut self, t: &Telemetry) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_newest_samples() {
        let mut t = Trace::new(3);
        assert!(t.is_empty());
        for v in 1..=5 {
            t.push(v as f32);
        }
        assert_eq!(t.iter().collect::<Vec<_>>(), [3.0, 4.0, 5.0]);
        assert_eq!((t.len(), t.last()), (3, Some(5.0)));
    }

    #[test]
    fn mean_and_peak_of_the_newest_samples() {
        let mut t = Trace::new(8);
        assert_eq!((t.mean_last(4), t.peak_last(4)), (0.0, 0.0));
        for v in [100.0, 1.0, -5.0, 3.0] {
            t.push(v);
        }
        assert!((t.mean_last(3) + 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(t.peak_last(3), -5.0);
        assert_eq!(t.peak_last(10), 100.0);
    }

    #[test]
    fn the_range_never_collapses() {
        let mut t = Trace::new(8);
        assert_eq!(t.range(2.0), (-1.0, 1.0));
        t.push(10.0);
        t.push(10.2);
        let (lo, hi) = t.range(2.0);
        assert!((lo - 9.1).abs() < 1e-5 && (hi - 11.1).abs() < 1e-5);
        t.push(20.0);
        assert_eq!(t.range(2.0), (10.0, 20.0));
    }
}
