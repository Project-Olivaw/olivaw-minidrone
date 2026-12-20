//! Register map of the MPU-6500 / 9250 / 9255 family (InvenSense register map, the layout is
//! shared; `docs/reverse-engineering/01-sources.md` says which document was opened).
#![allow(missing_docs)]

pub const SMPLRT_DIV: u8 = 0x19;
pub const CONFIG: u8 = 0x1A;
pub const GYRO_CONFIG: u8 = 0x1B;
pub const ACCEL_CONFIG: u8 = 0x1C;
pub const ACCEL_CONFIG2: u8 = 0x1D;
pub const ACCEL_XOUT_H: u8 = 0x3B;
pub const SIGNAL_PATH_RESET: u8 = 0x68;
pub const USER_CTRL: u8 = 0x6A;
pub const PWR_MGMT_1: u8 = 0x6B;
pub const PWR_MGMT_2: u8 = 0x6C;
pub const WHO_AM_I: u8 = 0x75;

/// Set in the first byte of an SPI transfer to read.
pub const READ: u8 = 0x80;
/// PWR_MGMT_1: device reset.
pub const H_RESET: u8 = 0x80;
/// PWR_MGMT_1: clock from the gyro PLL.
pub const CLK_PLL: u8 = 0x01;
/// SIGNAL_PATH_RESET: gyro, accelerometer and temperature paths.
pub const PATH_RESET_ALL: u8 = 0x07;
/// USER_CTRL: I2C_IF_DIS, the serial interface answers SPI only.
pub const I2C_IF_DIS: u8 = 0x10;
