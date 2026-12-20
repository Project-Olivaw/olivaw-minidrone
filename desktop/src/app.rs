//! The window: owns the transport and the session, and lays the panels out.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use eframe::egui;
use mini_bench::report;
use mini_bench::session::{Link, Session};
use mini_bench::transport::Transport;
use mini_bench::transport::serial::{PortEntry, SerialTransport, list_ports};
use mini_bench::transport::simulated::{Bench, SharedBench, SimulatedDrone};
use mini_bench::wizard::{Position, Spin, Wizard};

use crate::Options;
use crate::ui::theme;

/// The tabs of the central area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Plots and numbers.
    Telemetry,
    /// The wizard.
    PinCheck,
    /// The firmware's log text.
    Log,
}

/// What the motor rows hold between frames.
pub struct MotorPanel {
    /// Chosen duty per motor, thousandths.
    pub duty_permille: [u16; 4],
    /// Chosen duration, milliseconds.
    pub duration_ms: u16,
    /// Why the last press did nothing, if it did nothing.
    pub refusal: Option<&'static str>,
}

/// What the wizard tab holds between frames.
pub struct WizardPanel {
    /// The walk.
    pub wizard: Wizard,
    /// The multimeter reading being typed.
    pub multimeter_mv: String,
    /// The answers being chosen for a motor step.
    pub seen: Position,
    /// See `seen`.
    pub spin: Spin,
    /// When "Check" was pressed on the turn step: judged two seconds later.
    pub turn_check_at: Option<u64>,
    /// Where the last report went, or why it could not be written.
    pub saved: Option<Result<PathBuf, String>>,
}

/// The app.
pub struct BenchApp {
    started: Instant,
    /// The link, when connected.
    pub transport: Option<Box<dyn Transport>>,
    /// The conversation.
    pub session: Session,
    /// The simulated bench, when the link is the simulated drone.
    pub bench: Option<SharedBench>,
    /// Ports found at the last refresh.
    pub ports: Vec<PortEntry>,
    /// The port chosen in the list.
    pub chosen_port: Option<String>,
    /// Why the last connection attempt failed.
    pub connect_error: Option<String>,
    /// The tab shown.
    pub tab: Tab,
    /// Motor rows.
    pub motors: MotorPanel,
    /// Wizard tab.
    pub wizard: WizardPanel,
    screenshot: Option<PathBuf>,
    screenshot_rx: Option<Receiver<Result<(), String>>>,
    demo: Option<u32>,
}

impl BenchApp {
    /// Build the app and connect if the command line asked for it.
    pub fn new(cc: &eframe::CreationContext<'_>, options: Options) -> Self {
        theme::apply(&cc.egui_ctx);
        let ports = list_ports();
        let mut app = Self {
            started: Instant::now(),
            transport: None,
            session: Session::new(),
            bench: None,
            chosen_port: ports.first().map(|p| p.path.clone()),
            ports,
            connect_error: None,
            tab: match options.tab.as_deref() {
                Some("pin-check") => Tab::PinCheck,
                Some("log") => Tab::Log,
                _ => Tab::Telemetry,
            },
            motors: MotorPanel {
                duty_permille: [100; 4],
                duration_ms: 1000,
                refusal: None,
            },
            wizard: WizardPanel {
                wizard: Wizard::new(),
                multimeter_mv: String::new(),
                seen: Position::None,
                spin: Spin::Unknown,
                turn_check_at: None,
                saved: None,
            },
            screenshot: options.screenshot,
            screenshot_rx: None,
            demo: (options.demo && options.simulate).then_some(0),
        };
        if options.simulate {
            app.connect_simulated();
        } else if let Some(port) = options.port {
            app.chosen_port = Some(port.clone());
            app.connect_serial(&port);
        }
        app
    }

    /// Milliseconds since the app started: the session's clock.
    pub fn now_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    fn reset_session(&mut self) {
        self.session = Session::new();
        self.wizard.wizard = Wizard::new();
        self.wizard.saved = None;
        self.motors.refusal = None;
        self.connect_error = None;
    }

    /// Connect to the simulated drone.
    pub fn connect_simulated(&mut self) {
        self.reset_session();
        let bench: SharedBench = Arc::new(Mutex::new(Bench::default()));
        self.transport = Some(Box::new(SimulatedDrone::new(bench.clone())));
        self.bench = Some(bench);
    }

    /// Connect to a serial port.
    pub fn connect_serial(&mut self, path: &str) {
        self.reset_session();
        self.bench = None;
        match SerialTransport::open(path) {
            Ok(t) => self.transport = Some(Box::new(t)),
            Err(e) => {
                self.transport = None;
                self.connect_error = Some(e);
            }
        }
    }

    /// Drop the link. A stop goes out first.
    pub fn disconnect(&mut self) {
        self.session.stop();
        self.flush();
        self.transport = None;
        self.bench = None;
    }

    /// Look for ports again.
    pub fn refresh_ports(&mut self) {
        self.ports = list_ports();
        if !self
            .ports
            .iter()
            .any(|p| Some(&p.path) == self.chosen_port.as_ref())
        {
            self.chosen_port = self.ports.first().map(|p| p.path.clone());
        }
    }

    /// STOP: from the button and from the space bar.
    pub fn stop(&mut self) {
        self.session.stop();
        self.flush();
        self.motors.refusal = None;
    }

    fn flush(&mut self) {
        if let Some(t) = self.transport.as_mut() {
            for frame in self.session.take_outbox() {
                t.send(&frame);
            }
        } else {
            self.session.take_outbox();
        }
    }

    /// Write the wizard's report under `reports/`.
    pub fn save_report(&mut self) {
        let (stamp, when) = report::now();
        let meta = report::Meta {
            when,
            link: self
                .transport
                .as_ref()
                .map_or_else(|| "not connected".to_owned(), |t| t.describe()),
            info: self.session.info,
        };
        let dir = PathBuf::from("reports");
        self.wizard.saved = Some(
            report::save(&dir, &self.wizard.wizard, &meta, &stamp)
                .map_err(|e| format!("could not write the report: {e}")),
        );
    }

    fn pump(&mut self) {
        let now = self.now_ms();
        if let Some(t) = self.transport.as_mut() {
            for event in t.poll() {
                self.session.on_event(now, event);
            }
            self.session.tick(now);
        }
        self.flush();
        if self.session.closed.is_some() {
            self.transport = None;
        }
    }

    /// `--demo`: what a person at the simulated bench might do in the first seconds, by script.
    /// Every action goes through the same calls as the buttons and sliders.
    fn demo(&mut self) {
        let (Some(stage), Some(bench)) = (self.demo, self.bench.clone()) else {
            return;
        };
        let now = self.now_ms();
        let due = [2600, 3200, 3600, 4300, 4700, 5300];
        if due.get(stage as usize).is_none_or(|t| now < *t) {
            return;
        }
        self.demo = Some(stage + 1);
        let Ok(mut b) = bench.lock() else { return };
        match stage {
            0 => {
                b.pitch_deg = 18.0;
                let o =
                    mini_bench::wizard::judge(mini_bench::wizard::Step::Identify, &self.session.snapshot());
                self.wizard.wizard.record(o);
            }
            1 => (b.pitch_deg, b.roll_deg) = (0.0, -12.0),
            2 => {
                b.roll_deg = 0.0;
                self.session.set_props_off(true);
            }
            3 => {
                self.motors.refusal = self
                    .session
                    .motor_test(now, 2, 150, 900)
                    .err()
                    .map(mini_bench::session::Refusal::text);
            }
            4 => b.yaw_rate_dps = 40.0,
            _ => b.yaw_rate_dps = 0.0,
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else {
            return;
        };
        if let Some(rx) = &self.screenshot_rx {
            if let Ok(result) = rx.try_recv() {
                match result {
                    Ok(()) => println!("screenshot saved to {}", path.display()),
                    Err(e) => eprintln!("screenshot failed: {e}"),
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }
        // wait until the simulated drone has calibrated and the plots have something to show
        if self.now_ms() < 6000 {
            return;
        }
        let (tx, rx) = channel();
        self.screenshot_rx = Some(rx);
        let repaint = ctx.clone();
        ctx.request_screenshot(move |image| {
            let _ = tx.send(save_png(&path, &image));
            repaint.request_repaint();
        });
    }
}

fn save_png(path: &std::path::Path, image: &egui::ColorImage) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.width() as u32,
        image.height() as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(image.as_raw()).map_err(|e| e.to_string())
}

impl eframe::App for BenchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.pump();
        self.demo();
        let ctx = ui.ctx().clone();
        // STOP on the space bar, whatever has the focus. The key press is taken out of the
        // input before any widget sees it: a focused "Spin" button must not also be clicked by it.
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space)) {
            self.stop();
        }
        crate::ui::top::show(self, ui);
        crate::ui::side::show(self, ui);
        egui::CentralPanel::default().show(ui, |ui| match self.tab {
            Tab::Telemetry => crate::ui::telemetry::show(self, ui),
            Tab::PinCheck => crate::ui::wizard::show(self, ui),
            Tab::Log => crate::ui::log::show(self, ui),
        });
        self.flush();
        self.screenshot(&ctx);
        // telemetry arrives at 25 Hz whether or not the mouse moves
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
}

impl BenchApp {
    /// The link state now.
    pub fn link(&self) -> Link {
        if self.transport.is_none() {
            return Link::Waiting;
        }
        self.session.link(self.now_ms())
    }
}
