//! The flight controller with no hardware in it. The board hands [`Core::tick`] a raw IMU sample
//! and a battery voltage every 2 ms and writes the four duties it returns; frames from Wi-Fi and
//! from USB serial go through [`Core::handle_frame`]. The SITL (`mini-sitl`) and the desktop
//! app's simulated drone drive exactly the same two calls.
//!
//! "Safe" for this robot means **all four motors at zero duty**. The safety contract is
//! `tests/safety.rs`, `tests/stop.rs`, `tests/bench.rs` and `tests/session.rs`: boots with the motors off, arming needs a low
//! throttle and a level, still drone with a battery, a stop always works, link loss levels and
//! ramps down, a tilt past the limit or a lost IMU cuts the motors, and a motor test runs only
//! disarmed, for one motor, at a limited duty, for a limited time, with the token the drone
//! gave to the ground station that confirmed the propellers are off. Never weaken those tests.
//!
//! The control maths comes from olivaw-drone's `drone-control`, unchanged. This crate is not
//! olivaw-drone's `drone-core`: that one is built around its own constants, I2C IMU samples and
//! frames, and has neither the propellers-off gate nor the calibration commands.
#![no_std]

pub mod battery;
pub mod calib;
mod commands;
pub mod config;
pub mod core;
mod report;
pub mod supervisor;
pub mod tuning;

pub use crate::core::{Core, Inputs, Outcome};
pub use mini_imu::{ImuSample, RawSample};
pub use mini_proto::{AckCode, Command, ParamId, Reason, State, Status, Telemetry, Token};
pub use supervisor::{Drive, Observed, Supervisor};
