//! The bench app's logic, apart from the window: transports, the session with the drone, the
//! STOP latch, the pin-check wizard and its report, the recorder and the headless check. `main.rs` puts an egui window on top.
//!
//! This app is for the bench, propellers off. It cannot arm the drone: there is no code path
//! here that sends an arm frame or a setpoint.

pub mod headless;
pub mod history;
pub mod pump;
pub mod record;
pub mod report;
pub mod session;
pub mod status;
pub mod stop;
pub mod transport;
pub mod wizard;
