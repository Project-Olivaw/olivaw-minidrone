//! The window: owns the transport and the session, and lays the panels out.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use eframe::egui;
use mini_bench::pump;
use mini_bench::record::Recorder;
use mini_bench::report;
use mini_bench::session::{Link, Session};
use mini_bench::transport::Transport;
use mini_bench::transport::serial::{PortEntry, SerialTransport, list_ports};
use mini_bench::transport::simulated::{Bench, SharedBench, SimulatedDrone};
use mini_bench::transport::udp::{UdpTransport, default_address};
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
    /// The drone's address for a UDP connection, as typed.
    pub udp_address: String,
    /// Why the last connection attempt failed.
    pub connect_error: Option<String>,
    /// The files this connection is recorded into.
    pub recorder: Option<Recorder>,
    /// Why nothing is being recorded, when it should be.
    pub record_error: Option<String>,
    log_dir: Option<PathBuf>,
    /// The tab shown.
    pub tab: Tab,
    /// Motor rows.
    pub motors: MotorPanel,
    /// Wizard tab.
    pub wizard: WizardPanel,
    pub(crate) screenshot: Option<PathBuf>,
    pub(crate) screenshot_rx: Option<Receiver<Result<(), String>>>,
    pub(crate) demo: Option<u32>,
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
            udp_address: options.udp.clone().unwrap_or_else(default_address),
            connect_error: None,
            recorder: None,
            record_error: None,
            log_dir: options.log_dir,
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
        } else if options.udp.is_some() {
            app.connect_udp();
        }
        app
    }

    /// Milliseconds since the app started: the session's clock.
    pub fn now_ms(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    /// A new link: a new session (nothing ticked, nothing confirmed), a new wizard walk and
    /// new recording files.
    fn attach(&mut self, transport: Result<Box<dyn Transport>, String>) {
        self.session = Session::new();
        self.wizard.wizard = Wizard::new();
        self.wizard.saved = None;
        self.motors.refusal = None;
        self.recorder = None;
        self.record_error = None;
        self.connect_error = None;
        match transport {
            Ok(t) => {
                self.session.telemetry_hz = t.telemetry_hz();
                if let Some(dir) = &self.log_dir {
                    match Recorder::create(dir, &report::now().0) {
                        Ok(mut r) => {
                            r.event(self.now_ms(), "link", &t.describe());
                            self.recorder = Some(r);
                        }
                        Err(e) => {
                            self.record_error = Some(format!("not recording ({}): {e}", dir.display()));
                        }
                    }
                }
                self.transport = Some(t);
            }
            Err(e) => {
                self.transport = None;
                self.connect_error = Some(e);
            }
        }
    }

    /// Connect to the simulated drone.
    pub fn connect_simulated(&mut self) {
        let bench: SharedBench = Arc::new(Mutex::new(Bench::default()));
        self.attach(Ok(Box::new(SimulatedDrone::new(bench.clone()))));
        self.bench = Some(bench);
    }

    /// Connect to a serial port.
    pub fn connect_serial(&mut self, path: &str) {
        self.bench = None;
        self.attach(SerialTransport::open(path).map(|t| Box::new(t) as Box<dyn Transport>));
    }

    /// Connect over UDP to the address in the field.
    pub fn connect_udp(&mut self) {
        self.bench = None;
        let address = self.udp_address.trim().to_owned();
        self.attach(UdpTransport::open(&address).map(|t| Box::new(t) as Box<dyn Transport>));
    }

    /// Drop the link. A stop goes out first.
    pub fn disconnect(&mut self) {
        let now = self.now_ms();
        self.session.stop(now);
        self.flush();
        if let Some(r) = self.recorder.as_mut() {
            r.event(now, "link", "disconnected");
        }
        self.transport = None;
        self.recorder = None;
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

    /// STOP: from the button and from the space bar. The session repeats it until the drone
    /// acknowledges.
    pub fn stop(&mut self) {
        let now = self.now_ms();
        self.session.stop(now);
        self.flush();
        self.motors.refusal = None;
    }

    fn flush(&mut self) {
        let now = self.now_ms();
        let transport: Option<&mut dyn Transport> = match self.transport.as_mut() {
            Some(t) => Some(&mut **t),
            None => None,
        };
        pump::flush(transport, &mut self.session, self.recorder.as_mut(), now);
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
        match self.transport.as_mut() {
            Some(t) => pump::pump(t.as_mut(), &mut self.session, self.recorder.as_mut(), now),
            None => self.flush(),
        }
        if self.session.closed.is_some() {
            self.transport = None;
            self.recorder = None;
        }
        if let Some(e) = self.recorder.as_ref().and_then(Recorder::failed) {
            self.record_error = Some(e.to_owned());
            self.recorder = None;
        }
    }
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
