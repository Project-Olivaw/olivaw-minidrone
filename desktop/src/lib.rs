//! The bench app's logic, apart from the window: transports, the session with the drone, the
//! pin-check wizard and its report. `main.rs` puts an egui window on top.
//!
//! This app is for the bench, propellers off. It cannot arm the drone: there is no code path
//! here that sends an arm frame or a setpoint.

pub mod history;
pub mod report;
pub mod session;
pub mod transport;
pub mod wizard;
