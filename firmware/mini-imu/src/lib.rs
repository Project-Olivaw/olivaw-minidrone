//! MPU-6500 on SPI: the driver and the conversion from raw counts to body-frame units.
//!
//! olivaw-drone's `drone-imu` talks I2C to an MPU-6050 and reads its scaling from that drone's
//! constants, so it does not fit this board; the register layout is the same family and the
//! decoding is the same idea. The conversion is pure and host-tested; the driver is tested
//! against a scripted SPI device.
#![no_std]

pub mod driver;
pub mod regs;
pub mod units;

pub use driver::{Chip, Config, Error, Mpu6500, RawSample, decode};
pub use units::{ImuSample, to_body};
