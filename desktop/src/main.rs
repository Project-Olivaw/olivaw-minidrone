//! `mini-bench`: the Olivaw Minidrone bench app.
//!
//! ```text
//! mini-bench                     pick a serial port in the window
//! mini-bench --port /dev/cu.wchusbserial10
//! mini-bench --simulate          no hardware: the firmware's core runs in this process
//! mini-bench --list-ports
//! mini-bench --simulate --screenshot shot.png [--tab pin-check]   save one frame and quit
//! mini-bench --simulate --demo   the simulated bench moves by script (for screenshots)
//! ```
//!
//! Propellers off. This app cannot arm the drone.

mod app;
mod ui;

use std::path::PathBuf;

use eframe::egui;
use mini_bench::transport::serial::list_ports;

/// What the command line asked for.
#[derive(Debug, Default)]
pub struct Options {
    /// Start connected to the simulated drone.
    pub simulate: bool,
    /// Start connected to this port.
    pub port: Option<String>,
    /// Save a screenshot here after a few seconds, then quit.
    pub screenshot: Option<PathBuf>,
    /// Which tab to show first: telemetry, pin-check or log.
    pub tab: Option<String>,
    /// With the simulated drone: move its bench and press a few buttons by script, so a
    /// screenshot shows the plots doing something.
    pub demo: bool,
}

const USAGE: &str = "usage: mini-bench [--simulate [--demo]] [--port <path>] [--list-ports] [--screenshot <file.png>] [--tab telemetry|pin-check|log]";

fn parse(args: &[String]) -> Result<Option<Options>, String> {
    let mut options = Options::default();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--simulate" => options.simulate = true,
            "--demo" => options.demo = true,
            "--port" => options.port = Some(value("--port")?),
            "--screenshot" => options.screenshot = Some(PathBuf::from(value("--screenshot")?)),
            "--tab" => options.tab = Some(value("--tab")?),
            "--list-ports" => {
                let ports = list_ports();
                if ports.is_empty() {
                    println!(
                        "no serial ports. Plug the DevKit in with a data cable (docs/05-stock-firmware.md)."
                    );
                }
                for p in ports {
                    println!(
                        "{}  {}{}",
                        p.path,
                        p.label,
                        if p.looks_like_devkit {
                            "  <- CH340, likely the DevKit"
                        } else {
                            ""
                        }
                    );
                }
                return Ok(None);
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(None);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    Ok(Some(options))
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = match parse(&args) {
        Ok(Some(o)) => o,
        Ok(None) => return std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            return std::process::ExitCode::from(2);
        }
    };
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Olivaw Minidrone bench")
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([1000.0, 640.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Olivaw Minidrone bench",
        native,
        Box::new(move |cc| Ok(Box::new(app::BenchApp::new(cc, options)))),
    );
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("the window could not start: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn command_line() {
        let o = parse(&args("--simulate --screenshot a.png --tab pin-check"))
            .unwrap()
            .unwrap();
        assert!(o.simulate && o.port.is_none());
        assert_eq!(
            (o.screenshot, o.tab.as_deref()),
            (Some(PathBuf::from("a.png")), Some("pin-check"))
        );
        assert_eq!(
            parse(&args("--port /dev/cu.x")).unwrap().unwrap().port.as_deref(),
            Some("/dev/cu.x")
        );
        assert!(parse(&args("--port")).is_err());
        assert!(parse(&args("--arm")).is_err(), "there is no such thing here");
    }
}
