//! The recorder: every telemetry frame into one CSV file, and everything else that happened
//! (commands sent, answers, the firmware's log lines, the link opening and closing) into a
//! second one, for tuning and for working out afterwards what a bench session did.
//!
//! Two files per connection, in `logs/` (ignored by git):
//!
//! ```text
//! bench-<YYYYMMDD-HHMMSS>-telemetry.csv   one row per telemetry frame, engineering units and raw counts
//! bench-<YYYYMMDD-HHMMSS>-events.csv      host_ms,kind,text
//! ```

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use mini_proto::Telemetry;

/// The header of the telemetry file. `host_ms` is this app's clock, `drone_ms` the drone's.
pub const TELEMETRY_HEADER: &str = "host_ms,drone_ms,state,reason,flags,\
roll_deg,pitch_deg,yaw_deg,gyro_x_dps,gyro_y_dps,gyro_z_dps,accel_x_g,accel_y_g,accel_z_g,\
raw_gyro_x,raw_gyro_y,raw_gyro_z,raw_accel_x,raw_accel_y,raw_accel_z,\
duty_m1_permille,duty_m2_permille,duty_m3_permille,duty_m4_permille,\
vbat_mv,throttle_cap_permille,loop_us,period_us";

/// The header of the events file.
pub const EVENTS_HEADER: &str = "host_ms,kind,text";

/// Rows between two flushes to disk: one second of serial telemetry.
const FLUSH_EVERY: u32 = 25;

/// One telemetry frame as a CSV row (no newline).
pub fn telemetry_row(host_ms: u64, t: &Telemetry) -> String {
    let [roll, pitch, yaw] = t.rpy_cdeg.map(|v| f32::from(v) / 100.0);
    let [gx, gy, gz] = t.gyro_ddps.map(|v| f32::from(v) / 10.0);
    let [ax, ay, az] = t.accel_mg.map(|v| f32::from(v) / 1000.0);
    let [rgx, rgy, rgz] = t.raw_gyro;
    let [rax, ray, raz] = t.raw_accel;
    let [m1, m2, m3, m4] = t.duty_permille;
    format!(
        "{host_ms},{},{:?},{:?},{:#04x},{roll:.2},{pitch:.2},{yaw:.2},{gx:.1},{gy:.1},{gz:.1},\
         {ax:.3},{ay:.3},{az:.3},{rgx},{rgy},{rgz},{rax},{ray},{raz},{m1},{m2},{m3},{m4},{},{},{},{}",
        t.ms, t.state, t.reason, t.flags, t.vbat_mv, t.throttle_cap_permille, t.loop_us, t.period_us
    )
}

/// A CSV field: quoted when it holds a comma, a quote or a line break.
pub fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

/// The two open files.
#[derive(Debug)]
pub struct Recorder {
    telemetry: BufWriter<File>,
    events: BufWriter<File>,
    telemetry_path: PathBuf,
    events_path: PathBuf,
    since_flush: u32,
    failed: Option<String>,
}

impl Recorder {
    /// Create both files in `dir` (made if missing), named after `stamp`.
    pub fn create(dir: &Path, stamp: &str) -> std::io::Result<Self> {
        std::fs::create_dir_all(dir)?;
        let telemetry_path = dir.join(format!("bench-{stamp}-telemetry.csv"));
        let events_path = dir.join(format!("bench-{stamp}-events.csv"));
        let mut telemetry = BufWriter::new(File::create(&telemetry_path)?);
        let mut events = BufWriter::new(File::create(&events_path)?);
        writeln!(telemetry, "{TELEMETRY_HEADER}")?;
        writeln!(events, "{EVENTS_HEADER}")?;
        Ok(Self {
            telemetry,
            events,
            telemetry_path,
            events_path,
            since_flush: 0,
            failed: None,
        })
    }

    fn note(&mut self, result: std::io::Result<()>) {
        if let Err(e) = result
            && self.failed.is_none()
        {
            self.failed = Some(format!("recording stopped: {e}"));
        }
    }

    /// Add one telemetry frame.
    pub fn telemetry(&mut self, host_ms: u64, t: &Telemetry) {
        if self.failed.is_some() {
            return;
        }
        let row = telemetry_row(host_ms, t);
        let mut result = writeln!(self.telemetry, "{row}");
        self.since_flush += 1;
        if result.is_ok() && self.since_flush >= FLUSH_EVERY {
            self.since_flush = 0;
            result = self.telemetry.flush();
        }
        self.note(result);
    }

    /// Add one event. Events are rare and are what one looks for after something went wrong,
    /// so each is flushed at once.
    pub fn event(&mut self, host_ms: u64, kind: &str, text: &str) {
        if self.failed.is_some() {
            return;
        }
        let result = writeln!(self.events, "{host_ms},{},{}", csv_field(kind), csv_field(text))
            .and_then(|()| self.events.flush());
        self.note(result);
    }

    /// Write out what is still in memory.
    pub fn flush(&mut self) {
        let result = self.telemetry.flush().and_then(|()| self.events.flush());
        self.note(result);
    }

    /// The telemetry file.
    pub fn telemetry_path(&self) -> &Path {
        &self.telemetry_path
    }

    /// The events file.
    pub fn events_path(&self) -> &Path {
        &self.events_path
    }

    /// Why recording stopped, if a write failed (a full disk, a removed folder).
    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use mini_proto::{Reason, State};

    use super::*;

    fn frame() -> Telemetry {
        Telemetry {
            ms: 1234,
            state: State::MotorTest,
            reason: Reason::Boot,
            flags: 0x14,
            rpy_cdeg: [150, -275, 9000],
            gyro_ddps: [12, -3, 0],
            accel_mg: [-20, 15, 1003],
            raw_gyro: [1, -2, 3],
            raw_accel: [-4, 5, 4096],
            duty_permille: [0, 0, 120, 0],
            vbat_mv: 3870,
            throttle_cap_permille: 1000,
            loop_us: 140,
            period_us: 2000,
        }
    }

    #[test]
    fn a_row_has_one_value_per_column() {
        let row = telemetry_row(42, &frame());
        assert_eq!(row.split(',').count(), TELEMETRY_HEADER.split(',').count());
        assert_eq!(
            row,
            "42,1234,MotorTest,Boot,0x14,1.50,-2.75,90.00,1.2,-0.3,0.0,-0.020,0.015,1.003,\
             1,-2,3,-4,5,4096,0,0,120,0,3870,1000,140,2000"
        );
    }

    #[test]
    fn fields_with_commas_and_quotes_are_quoted() {
        assert_eq!(csv_field("plain text"), "plain text");
        assert_eq!(csv_field("a, b"), "\"a, b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
    }

    #[test]
    fn both_files_are_written_and_can_be_read_back() {
        let dir = std::env::temp_dir().join(format!("mini-bench-record-{}", std::process::id()));
        let mut r = Recorder::create(&dir, "20261220-010101").unwrap();
        r.telemetry(10, &frame());
        r.telemetry(50, &frame());
        r.event(12, "sent", "motor test");
        r.event(30, "log", "WARN - a, b");
        r.flush();
        assert!(r.failed().is_none());
        let telemetry = std::fs::read_to_string(r.telemetry_path()).unwrap();
        let events = std::fs::read_to_string(r.events_path()).unwrap();
        assert!(
            r.telemetry_path()
                .ends_with("bench-20261220-010101-telemetry.csv")
        );
        assert_eq!(telemetry.lines().count(), 3);
        assert_eq!(telemetry.lines().next(), Some(TELEMETRY_HEADER));
        assert_eq!(
            events.lines().collect::<Vec<_>>(),
            [EVENTS_HEADER, "12,sent,motor test", "30,log,\"WARN - a, b\""]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_folder_that_cannot_be_made_is_an_error_not_a_panic() {
        let file = std::env::temp_dir().join(format!("mini-bench-not-a-dir-{}", std::process::id()));
        std::fs::write(&file, b"x").unwrap();
        assert!(Recorder::create(&file.join("logs"), "x").is_err());
        std::fs::remove_file(&file).unwrap();
    }
}
