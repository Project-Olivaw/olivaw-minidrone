//! Battery voltage from the ADC code. docs/derivations/06-battery-adc.md.
//!
//! VBAT reaches GPIO36 through R11 (10k, top) and R10 (33k, bottom): the pin sees 33/43 of the
//! battery. A full cell (4.2 V) puts 3.22 V on the pin, beyond what the ESP32's converter
//! measures well at 11 dB (trusted to 2450 mV, full scale near 3.1 V). So the reading clips for
//! a cell above about 4.0 V and is only approximately right above 3.2 V: good enough to see
//! "low" and "critical", which sit at 3.35 V and 3.2 V, and it wants a two-point calibration
//! against a multimeter (`ADC_GAIN_PERMILLE`, `ADC_OFFSET_MV`).
//!
//! olivaw-fw's `olivaw-battery` crate has the same idea for a different divider and a 2S pack;
//! it is not reused because its thresholds and filter are the car's.

use mini_params as p;

/// One conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    /// Voltage at the pin, millivolt, from the nominal line.
    pub pin_mv: u16,
    /// Battery voltage, millivolt, after the divider and the calibration.
    pub vbat_mv: u16,
    /// The pin is above the range the converter is trusted in.
    pub above_linear: bool,
    /// The converter is at full scale: the battery is at least `vbat_mv`.
    pub clipped: bool,
}

/// Voltage at the pin for a raw 12-bit code: a straight line through the two nominal points.
pub fn pin_mv(raw: u16) -> u16 {
    let raw = u32::from(raw).min(p::ADC_HI.0);
    let (r0, v0) = p::ADC_LO;
    let (r1, v1) = p::ADC_HI;
    if raw <= r0 {
        return (raw * v0 / r0.max(1)) as u16; // below the low point: straight to zero
    }
    (v0 + (raw - r0) * (v1 - v0) / (r1 - r0)) as u16
}

/// Battery voltage for a pin voltage: the divider, then the calibration.
pub fn vbat_mv(pin_mv: u16) -> u16 {
    let ideal = u32::from(pin_mv) * (p::DIVIDER_TOP_OHM + p::DIVIDER_BOTTOM_OHM) / p::DIVIDER_BOTTOM_OHM;
    let calibrated = ideal as i32 * p::ADC_GAIN_PERMILLE / 1000 + p::ADC_OFFSET_MV;
    calibrated.clamp(0, i32::from(u16::MAX)) as u16
}

/// Everything about one raw code (the board averages several conversions first).
pub fn reading(raw: u16) -> Reading {
    let pin = pin_mv(raw);
    Reading {
        pin_mv: pin,
        vbat_mv: vbat_mv(pin),
        above_linear: u32::from(pin) > p::ADC_LINEAR_MAX_MV,
        clipped: u32::from(raw) >= p::ADC_HI.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_divider_is_43_over_33() {
        // 3300 mV at the pin is 4300 mV at the battery
        assert_eq!(vbat_mv(3300), 4300);
        assert_eq!(vbat_mv(0), 0);
    }

    #[test]
    fn the_nominal_line_goes_through_its_two_points() {
        assert_eq!(pin_mv(190), 150);
        assert_eq!(pin_mv(4095), 3100);
        assert_eq!(pin_mv(0), 0);
        assert!(pin_mv(2000) > pin_mv(1999) || pin_mv(2000) == pin_mv(1999));
        assert_eq!(pin_mv(5000), 3100, "a code past full scale is full scale");
    }

    #[test]
    fn the_thresholds_are_measurable_and_a_full_cell_clips() {
        // derivations/06: the limits at rest (3.75 V), low (3.35 V) and critical (3.2 V) land below full scale
        let pin_at =
            |vbat_mv: u32| vbat_mv * p::DIVIDER_BOTTOM_OHM / (p::DIVIDER_TOP_OHM + p::DIVIDER_BOTTOM_OHM);
        assert!(pin_at(u32::from(p::BATTERY_ARM_MV)) < p::ADC_HI.1);
        assert!(pin_at(u32::from(p::BATTERY_LOW_MV)) < p::ADC_HI.1);
        assert!(pin_at(u32::from(p::BATTERY_CRITICAL_MV)) < p::ADC_HI.1);
        // a full cell is past full scale: the reading says "at least about 4.0 V"
        assert!(pin_at(4200) > p::ADC_HI.1);
        let full = reading(4095);
        assert!(full.clipped && full.above_linear);
        assert!((4000..4100).contains(&full.vbat_mv), "{}", full.vbat_mv);
        // the critical threshold sits right at the edge of the trusted range
        let critical = reading(3250);
        assert!(!critical.clipped);
    }
}
