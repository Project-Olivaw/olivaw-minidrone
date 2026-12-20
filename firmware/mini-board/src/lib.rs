//! Board support for the XW_Z1 V2.0 drone board carrying a classic ESP32 DevKit V1 (30 pins).
//! The only crate that knows the wiring. The pin numbers are read off the vendor's schematic
//! and agree with the vendor firmware's board file (`docs/reverse-engineering/03-pin-map.md`);
//! they stay `[measure]` until `docs/07-bench-bring-up.md` has been walked on the real board.
//!
//! Built only for `xtensa-esp32-none-elf`. Never flashed: see the status line in the README.
#![no_std]

pub mod battery;
pub mod board;
pub mod led;
pub mod motors;
pub mod serial;
pub mod spi;
pub mod watchdog;

pub use battery::Battery;
pub use board::{BOARD_NAME, Board, BoardError, Radio};
pub use led::Led;
pub use motors::{MotorPins, Motors};
pub use spi::ImuSpi;
pub use watchdog::Watchdog;
