//! The battery divider on GPIO36 (VP, ADC1 channel 0): raw 12-bit codes at 11 dB.
//!
//! The classic ESP32 has no calibration scheme in esp-hal, so this returns the raw code and
//! `mini_core::battery` turns it into millivolt with a nominal line and the two-point
//! calibration from `hardware/params.toml`. ADC2 is not used: it does not work with Wi-Fi on.

use esp_hal::Blocking;
use esp_hal::analog::adc::{Adc, AdcConfig, AdcPin, Attenuation};
use esp_hal::peripherals::{ADC1, GPIO36};

/// The battery sense input.
pub struct Battery {
    adc: Adc<'static, ADC1<'static>, Blocking>,
    pin: AdcPin<GPIO36<'static>, ADC1<'static>>,
}

impl Battery {
    /// Configure ADC1 on the sense pin.
    pub fn new(adc1: ADC1<'static>, pin: GPIO36<'static>) -> Self {
        let mut config = AdcConfig::new();
        let pin = config.enable_pin(pin, Attenuation::_11dB);
        Self {
            adc: Adc::new(adc1, config),
            pin,
        }
    }

    /// One conversion: the raw 12-bit code, or `None` if the converter failed.
    pub fn read_raw(&mut self) -> Option<u16> {
        nb::block!(self.adc.read_oneshot(&mut self.pin)).ok()
    }
}
