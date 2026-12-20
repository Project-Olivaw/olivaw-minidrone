//! The DevKit's own LED on GPIO2 (active high). GPIO2 is a strapping pin that must be low or
//! floating to enter the serial bootloader; an LED to ground does not disturb that.

use esp_hal::gpio::{AnyPin, Level, Output, OutputConfig};

/// The status LED.
pub struct Led {
    pin: Output<'static>,
}

impl Led {
    /// Configure the pin as an output, off.
    pub fn new(pin: AnyPin<'static>) -> Self {
        Self {
            pin: Output::new(pin, Level::Low, OutputConfig::default()),
        }
    }

    /// On or off.
    pub fn set(&mut self, on: bool) {
        self.pin.set_level(if on { Level::High } else { Level::Low });
    }
}
