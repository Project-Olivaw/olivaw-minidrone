//! The pin-check report: a Markdown file that says what was checked, what was seen, and what
//! to change. It goes into `desktop/reports/`, which git ignores: it describes one board.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use mini_proto::Info;

use crate::wizard::{Step, Verdict, Wizard};

/// What the report says about the run besides the steps.
#[derive(Debug, Clone, Default)]
pub struct Meta {
    /// Date and time, UTC.
    pub when: String,
    /// The port, or "simulated drone".
    pub link: String,
    /// What the drone said it is.
    pub info: Option<Info>,
}

/// Civil date and time (UTC) from seconds since 1970, as `(YYYYMMDD-HHMMSS, YYYY-MM-DD HH:MM:SS UTC)`.
pub fn timestamp(unix_s: u64) -> (String, String) {
    let (days, rem) = (unix_s / 86_400, unix_s % 86_400);
    let (h, m, s) = (rem / 3600, rem % 3600 / 60, rem % 60);
    // days since 1970-01-01 to a civil date (Howard Hinnant's algorithm)
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        format!("{year:04}{month:02}{day:02}-{h:02}{m:02}{s:02}"),
        format!("{year:04}-{month:02}-{day:02} {h:02}:{m:02}:{s:02} UTC"),
    )
}

/// Now, as [`timestamp`] gives it.
pub fn now() -> (String, String) {
    timestamp(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
}

fn verdict(v: Verdict) -> &'static str {
    match v {
        Verdict::Pass => "pass",
        Verdict::Fail => "FAIL",
        Verdict::Skipped => "skipped",
    }
}

/// The report as Markdown.
pub fn render(wizard: &Wizard, meta: &Meta) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# Pin check, Olivaw Minidrone\n");
    let _ = writeln!(out, "- When: {}", meta.when);
    let _ = writeln!(out, "- Link: {}", meta.link);
    match meta.info {
        Some(i) => {
            let board = match i.board {
                0 => "ESP32 DevKit V1 on XW_Z1 V2.0",
                255 => "simulated (no hardware: this report proves nothing about a real board)",
                _ => "unknown",
            };
            let _ = writeln!(
                out,
                "- Firmware: {}.{}.{}, protocol {}, board: {board}, IMU WHO_AM_I {:#04x}",
                i.fw[0], i.fw[1], i.fw[2], i.proto, i.who_am_i
            );
        }
        None => {
            let _ = writeln!(out, "- Firmware: did not answer the information request");
        }
    }
    let passed = wizard.all_passed();
    let _ = writeln!(
        out,
        "- Result: {}\n",
        if passed {
            "every step passed"
        } else {
            "NOT passed: do not go on to the tether rig"
        }
    );
    let _ = writeln!(out, "| Step | Result | Seen |\n|---|---|---|");
    for step in Step::ALL {
        match wizard.outcome(step) {
            Some(o) => {
                let _ = writeln!(
                    out,
                    "| {} | {} | {} |",
                    step.title(),
                    verdict(o.verdict),
                    o.measured
                );
            }
            None => {
                let _ = writeln!(out, "| {} | not reached | |", step.title());
            }
        }
    }
    let advice: Vec<_> = wizard.outcomes.iter().filter(|o| !o.advice.is_empty()).collect();
    if !advice.is_empty() {
        let _ = writeln!(out, "\n## What to do\n");
        for o in advice {
            let _ = writeln!(out, "- **{}**: {}", o.step.title(), o.advice);
        }
    }
    let _ = writeln!(
        out,
        "\nPropellers were off for all of this. A pass here means the wiring matches `hardware/params.toml`; \
         it says nothing yet about how the drone flies (docs/08-tether-rig.md comes next)."
    );
    out
}

/// Write the report into `dir` (created if missing). Returns the path.
pub fn save(dir: &Path, wizard: &Wizard, meta: &Meta, stamp: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("pin-check-{stamp}.md"));
    std::fs::write(&path, render(wizard, meta))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wizard::{Position, Spin, judge_motor};

    #[test]
    fn civil_dates() {
        assert_eq!(timestamp(0).1, "1970-01-01 00:00:00 UTC");
        assert_eq!(timestamp(951_782_400).1, "2000-02-29 00:00:00 UTC"); // a leap day
        assert_eq!(timestamp(1_797_724_800 + 3661).0, "20261220-010101");
    }

    #[test]
    fn the_report_lists_every_step_and_the_advice_for_failures() {
        let mut w = Wizard::new();
        w.record(judge_motor(0, Position::RearLeft, Spin::Ccw));
        let text = render(
            &w,
            &Meta {
                when: "2026-12-20 01:01:01 UTC".into(),
                link: "/dev/cu.wchusbserial10".into(),
                info: None,
            },
        );
        assert!(text.contains("NOT passed"));
        assert!(text.contains("| Motor output M1 (PWM1) | FAIL | rear left, counter-clockwise |"));
        assert!(text.contains("| Nose down | not reached | |"));
        assert!(text.contains("PWM1 must drive the front right motor"));
        assert_eq!(text.matches("\n| ").count(), 11, "a header and ten steps");
    }
}
