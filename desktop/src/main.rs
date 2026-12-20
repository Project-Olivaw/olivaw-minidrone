//! `mini-bench`: the Olivaw Minidrone bench app.
//!
//! ```text
//! mini-bench                     pick a serial port in the window
//! mini-bench --port /dev/cu.wchusbserial10
//! mini-bench --udp                the drone's access point, 192.168.4.1:2392 (--udp-to <ip:port> for another)
//! mini-bench --simulate          no hardware: the firmware's core runs in this process
//! mini-bench --list-ports
//! mini-bench --headless --port <path> [--seconds 5]   no window: listen, print a summary, exit 0 or 1
//! mini-bench --log-dir <dir> | --no-log               where each connection is recorded (default: logs/)
//! mini-bench --simulate --screenshot shot.png [--tab pin-check]   save one frame and quit
//! mini-bench --simulate --demo   the simulated bench moves by script (for screenshots)
//! ```
//!
//! Propellers off. This app cannot arm the drone.

mod app;
mod capture;
mod ui;

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use eframe::egui;
use mini_bench::record::Recorder;
use mini_bench::transport::Transport;
use mini_bench::transport::serial::{SerialTransport, list_ports};
use mini_bench::transport::simulated::{Bench, SimulatedDrone};
use mini_bench::transport::udp::{UdpTransport, default_address};

/// What the command line asked for.
#[derive(Debug)]
pub struct Options {
    /// Start connected to the simulated drone.
    pub simulate: bool,
    /// Start connected to this port.
    pub port: Option<String>,
    /// Start connected over UDP to this address.
    pub udp: Option<String>,
    /// No window: listen, print a summary and exit.
    pub headless: bool,
    /// How long a headless run listens.
    pub seconds: u64,
    /// Where connections are recorded; `None` with `--no-log`.
    pub log_dir: Option<PathBuf>,
    /// Save a screenshot here after a few seconds, then quit.
    pub screenshot: Option<PathBuf>,
    /// Which tab to show first: telemetry, pin-check or log.
    pub tab: Option<String>,
    /// With the simulated drone: move its bench and press a few buttons by script, so a
    /// screenshot shows the plots doing something.
    pub demo: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            simulate: false,
            port: None,
            udp: None,
            headless: false,
            seconds: 5,
            log_dir: Some(PathBuf::from("logs")),
            screenshot: None,
            tab: None,
            demo: false,
        }
    }
}

const USAGE: &str =
    "usage: mini-bench [--simulate [--demo] | --port <path> | --udp | --udp-to <ip:port>] [--list-ports]
                  [--headless [--seconds <n>]] [--log-dir <dir> | --no-log]
                  [--screenshot <file.png>] [--tab telemetry|pin-check|log]";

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
            "--udp" => options.udp = Some(default_address()),
            "--udp-to" => options.udp = Some(value("--udp-to")?),
            "--headless" => options.headless = true,
            "--seconds" => {
                options.seconds = value("--seconds")?
                    .parse()
                    .ok()
                    .filter(|s| (1..=3600).contains(s))
                    .ok_or_else(|| format!("--seconds needs a whole number from 1 to 3600\n{USAGE}"))?;
            }
            "--log-dir" => options.log_dir = Some(PathBuf::from(value("--log-dir")?)),
            "--no-log" => options.log_dir = None,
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
    let links = [options.simulate, options.port.is_some(), options.udp.is_some()];
    if links.iter().filter(|l| **l).count() > 1 {
        return Err(format!("choose one of --simulate, --port and --udp\n{USAGE}"));
    }
    if options.headless && !links.contains(&true) {
        return Err(format!("--headless needs --simulate, --port or --udp\n{USAGE}"));
    }
    Ok(Some(options))
}

/// `--headless`: no window. Exit code 0 when a drone answered, 1 when not.
fn headless(options: &Options) -> ExitCode {
    let opened: Result<Box<dyn Transport>, String> = if options.simulate {
        Ok(Box::new(SimulatedDrone::new(std::sync::Arc::new(
            std::sync::Mutex::new(Bench::default()),
        ))))
    } else if let Some(port) = &options.port {
        SerialTransport::open(port).map(|t| Box::new(t) as Box<dyn Transport>)
    } else {
        let address = options.udp.clone().unwrap_or_else(default_address);
        UdpTransport::open(&address).map(|t| Box::new(t) as Box<dyn Transport>)
    };
    let mut transport = match opened {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut recorder = options.log_dir.as_ref().and_then(|dir| {
        Recorder::create(dir, &mini_bench::report::now().0)
            .map_err(|e| eprintln!("not recording ({}): {e}", dir.display()))
            .ok()
    });
    let summary = mini_bench::headless::run(
        transport.as_mut(),
        Duration::from_secs(options.seconds),
        recorder.as_mut(),
    );
    print!("{}", summary.render());
    if let Some(r) = &recorder {
        println!("recorded:    {}", r.telemetry_path().display());
    }
    if summary.healthy() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = match parse(&args) {
        Ok(Some(o)) => o,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if options.headless {
        return headless(&options);
    }
    if options.screenshot.is_some() {
        // a window the system never draws (a locked screen) would wait for its frame for ever
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(60));
            eprintln!("no screenshot after 60 s: is the screen on and unlocked?");
            std::process::exit(1);
        });
    }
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
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("the window could not start: {e}");
            ExitCode::FAILURE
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
        let o = parse(&args("--udp --no-log")).unwrap().unwrap();
        assert_eq!((o.udp.as_deref(), o.log_dir), (Some("192.168.4.1:2392"), None));
        let o = parse(&args("--headless --simulate --seconds 2 --log-dir x"))
            .unwrap()
            .unwrap();
        assert!(o.headless && o.seconds == 2 && o.log_dir == Some(PathBuf::from("x")));
        assert!(parse(&args("--headless")).is_err(), "nothing to listen to");
        assert!(parse(&args("--simulate --udp")).is_err(), "one link at a time");
        assert!(parse(&args("--seconds 0")).is_err());
        assert!(parse(&args("--arm")).is_err(), "there is no such thing here");
    }
}
