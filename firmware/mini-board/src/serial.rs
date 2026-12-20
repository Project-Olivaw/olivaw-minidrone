//! The receive half of UART0 (GPIO3, through the DevKit's CH340 to USB).
//!
//! Only the receiver is taken. The transmit half stays with `esp-println`, which the log and
//! the bench link's frames both go through, so two writers never interleave bytes on GPIO1.

use esp_hal::Async;
use esp_hal::gpio::AnyPin;
use esp_hal::peripherals::UART0;
use esp_hal::uart::{Config, UartRx};

use crate::board::BoardError;

/// The async receiver.
pub type SerialRx = UartRx<'static, Async>;

/// Configure the receiver at `SERIAL_BAUD`, 8N1.
///
/// # Errors
///
/// [`BoardError::Serial`] if the configuration is rejected.
pub fn init(uart0: UART0<'static>, rx: AnyPin<'static>) -> Result<SerialRx, BoardError> {
    let config = Config::default().with_baudrate(mini_params::SERIAL_BAUD);
    Ok(UartRx::new(uart0, config)
        .map_err(|_| BoardError::Serial)?
        .with_rx(rx)
        .into_async())
}
