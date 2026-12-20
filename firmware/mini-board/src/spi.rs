//! The MPU-6500 on SPI2 (VSPI pins): SCK GPIO18, MISO GPIO19, MOSI GPIO23, chip select GPIO5.
//!
//! The chip select is a plain output driven around each transaction, so this type is an
//! `embedded_hal_async::spi::SpiDevice` and the driver in `mini-imu` needs nothing else.
//! GPIO5 is a strapping pin with a pull-up inside the ESP32: it idles high, which is "not
//! selected", through reset.

use embedded_hal_async::spi::{ErrorType, Operation, SpiBus, SpiDevice};
use esp_hal::Async;
use esp_hal::gpio::{AnyPin, Level, Output, OutputConfig};
use esp_hal::peripherals::SPI2;
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config, Spi};
use esp_hal::time::Rate;

use crate::board::BoardError;

/// The IMU's bus and its chip select.
pub struct ImuSpi {
    bus: Spi<'static, Async>,
    cs: Output<'static>,
}

impl ImuSpi {
    /// Configure SPI2 at `IMU_SPI_HZ` in `IMU_SPI_MODE`.
    ///
    /// # Errors
    ///
    /// [`BoardError::Spi`] if the clock configuration is rejected.
    pub fn new(
        spi2: SPI2<'static>,
        sck: AnyPin<'static>,
        miso: AnyPin<'static>,
        mosi: AnyPin<'static>,
        cs: AnyPin<'static>,
    ) -> Result<Self, BoardError> {
        let mode = if mini_params::IMU_SPI_MODE == 0 {
            Mode::_0
        } else {
            Mode::_3
        };
        let config = Config::default()
            .with_frequency(Rate::from_hz(mini_params::IMU_SPI_HZ))
            .with_mode(mode);
        let bus = Spi::new(spi2, config)
            .map_err(|_| BoardError::Spi)?
            .with_sck(sck)
            .with_miso(miso)
            .with_mosi(mosi)
            .into_async();
        Ok(Self {
            bus,
            cs: Output::new(cs, Level::High, OutputConfig::default()),
        })
    }
}

impl ErrorType for ImuSpi {
    type Error = esp_hal::spi::Error;
}

impl SpiDevice for ImuSpi {
    async fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Self::Error> {
        self.cs.set_low();
        let mut result = Ok(());
        for op in operations {
            result = match op {
                Operation::Read(buf) => SpiBus::read(&mut self.bus, buf).await,
                Operation::Write(buf) => SpiBus::write(&mut self.bus, buf).await,
                Operation::Transfer(read, write) => SpiBus::transfer(&mut self.bus, read, write).await,
                Operation::TransferInPlace(buf) => SpiBus::transfer_in_place(&mut self.bus, buf).await,
                Operation::DelayNs(_) => Ok(()), // the driver does not ask for delays inside a transaction
            };
            if result.is_err() {
                break;
            }
        }
        let flushed = SpiBus::flush(&mut self.bus).await;
        self.cs.set_high();
        result.and(flushed)
    }
}
