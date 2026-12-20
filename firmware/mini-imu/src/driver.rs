//! MPU-6500 over `embedded-hal-async` SPI. The chip select is the `SpiDevice`'s business.
//!
//! A read sets bit 7 of the register address; the chip then clocks out one byte per byte
//! clocked in and moves to the next register by itself, so a burst is one transfer.

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::spi::SpiDevice;

use crate::regs;

/// Which chip answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chip {
    /// MPU-6500: what the kit's module carries.
    Mpu6500,
    /// MPU-9250 (the magnetometer is not used).
    Mpu9250,
    /// MPU-9255.
    Mpu9255,
}

impl Chip {
    /// From the WHO_AM_I register.
    pub const fn from_who_am_i(v: u8) -> Option<Self> {
        match v {
            0x70 => Some(Self::Mpu6500),
            0x71 => Some(Self::Mpu9250),
            0x73 => Some(Self::Mpu9255),
            _ => None,
        }
    }

    /// Human name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Mpu6500 => "MPU6500",
            Self::Mpu9250 => "MPU9250",
            Self::Mpu9255 => "MPU9255",
        }
    }
}

/// Driver error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    /// The SPI transfer failed.
    Bus(E),
    /// WHO_AM_I is not an MPU-6500 family value (the value read). 0x00 or 0xFF means nothing is
    /// driving MISO: the module is missing, a joint is open, or chip select is not reaching it.
    UnknownChip(u8),
    /// A register did not read back what was written (register, value read): MOSI or the clock
    /// is not reaching the chip although MISO does.
    Readback(u8, u8),
}

/// Full-scale and filter configuration (register codes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// ACCEL_CONFIG full-scale code.
    pub accel_fs: u8,
    /// GYRO_CONFIG full-scale code.
    pub gyro_fs: u8,
    /// DLPF code for the gyro (CONFIG) and the accelerometer (ACCEL_CONFIG2).
    pub dlpf: u8,
    /// Output rate = 1 kHz / (1 + div).
    pub sample_div: u8,
}

impl Config {
    /// What the simulator assumes (`hardware/params.toml`).
    pub const BOARD: Self = Self {
        accel_fs: mini_params::IMU_ACCEL_FS,
        gyro_fs: mini_params::IMU_GYRO_FS,
        dlpf: mini_params::IMU_DLPF,
        sample_div: mini_params::IMU_SAMPLE_DIV,
    };
}

/// One reading, raw counts, chip frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RawSample {
    /// Accelerometer.
    pub accel: [i16; 3],
    /// Gyro.
    pub gyro: [i16; 3],
    /// Die temperature (raw).
    pub temp: i16,
}

/// The driver.
pub struct Mpu6500<S> {
    spi: S,
    chip: Chip,
    who_am_i: u8,
}

async fn read_reg<S: SpiDevice>(spi: &mut S, reg: u8) -> Result<u8, Error<S::Error>> {
    let mut buf = [reg | regs::READ, 0];
    spi.transfer_in_place(&mut buf).await.map_err(Error::Bus)?;
    Ok(buf[1])
}

impl<S: SpiDevice> Mpu6500<S> {
    /// Read WHO_AM_I and identify the chip.
    ///
    /// # Errors
    ///
    /// [`Error::Bus`] if the transfer fails, [`Error::UnknownChip`] for a foreign WHO_AM_I.
    pub async fn probe(mut spi: S) -> Result<Self, Error<S::Error>> {
        let who_am_i = read_reg(&mut spi, regs::WHO_AM_I).await?;
        match Chip::from_who_am_i(who_am_i) {
            Some(chip) => Ok(Self { spi, chip, who_am_i }),
            None => Err(Error::UnknownChip(who_am_i)),
        }
    }

    /// The identified chip.
    pub fn chip(&self) -> Chip {
        self.chip
    }

    /// The WHO_AM_I value read by [`Mpu6500::probe`].
    pub fn who_am_i(&self) -> u8 {
        self.who_am_i
    }

    async fn write(&mut self, reg: u8, v: u8) -> Result<(), Error<S::Error>> {
        self.spi.write(&[reg, v]).await.map_err(Error::Bus)
    }

    /// Reset, switch the serial interface to SPI only, wake on the PLL clock, set rate, ranges
    /// and low-pass filters, then read the gyro range back to prove the writes arrive.
    ///
    /// # Errors
    ///
    /// [`Error::Bus`] on a failed transfer, [`Error::Readback`] if the chip did not take the configuration.
    pub async fn init(&mut self, cfg: Config, delay: &mut impl DelayNs) -> Result<(), Error<S::Error>> {
        self.write(regs::PWR_MGMT_1, regs::H_RESET).await?;
        delay.delay_ms(100).await;
        self.write(regs::SIGNAL_PATH_RESET, regs::PATH_RESET_ALL).await?;
        delay.delay_ms(100).await;
        self.write(regs::USER_CTRL, regs::I2C_IF_DIS).await?;
        self.write(regs::PWR_MGMT_1, regs::CLK_PLL).await?;
        self.write(regs::PWR_MGMT_2, 0).await?;
        self.write(regs::SMPLRT_DIV, cfg.sample_div).await?;
        self.write(regs::CONFIG, cfg.dlpf & 0x07).await?;
        let gyro = (cfg.gyro_fs & 0x03) << 3;
        self.write(regs::GYRO_CONFIG, gyro).await?;
        self.write(regs::ACCEL_CONFIG, (cfg.accel_fs & 0x03) << 3).await?;
        self.write(regs::ACCEL_CONFIG2, cfg.dlpf & 0x07).await?;
        delay.delay_ms(20).await;
        let back = read_reg(&mut self.spi, regs::GYRO_CONFIG).await?;
        if back != gyro {
            return Err(Error::Readback(regs::GYRO_CONFIG, back));
        }
        Ok(())
    }

    /// Burst-read accelerometer, temperature and gyro (14 bytes from ACCEL_XOUT_H).
    ///
    /// # Errors
    ///
    /// [`Error::Bus`] if the transfer fails.
    pub async fn read(&mut self) -> Result<RawSample, Error<S::Error>> {
        let mut b = [0u8; 15];
        b[0] = regs::ACCEL_XOUT_H | regs::READ;
        self.spi.transfer_in_place(&mut b).await.map_err(Error::Bus)?;
        let mut data = [0u8; 14];
        data.copy_from_slice(&b[1..]);
        Ok(decode(&data))
    }
}

/// Big-endian burst to sample.
pub fn decode(b: &[u8; 14]) -> RawSample {
    let w = |i: usize| i16::from_be_bytes([b[i], b[i + 1]]);
    RawSample {
        accel: [w(0), w(2), w(4)],
        temp: w(6),
        gyro: [w(8), w(10), w(12)],
    }
}

#[cfg(test)]
#[path = "driver_tests.rs"]
mod tests;
