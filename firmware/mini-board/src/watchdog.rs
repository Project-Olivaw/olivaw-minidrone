//! The RTC watchdog. The LEDC keeps its last duty without any help from the CPU, so a firmware
//! that hangs with the motors on would leave them on. The control task feeds this watchdog every
//! tick; if it stops, the chip resets, the motor pins float and the pull-down on each MOSFET gate
//! turns the motor off. This is a backstop, not the disarm path: see `docs/13-safety.md`.

use esp_hal::peripherals::RTC_TIMER;
use esp_hal::rtc_cntl::{Rtc, RwdtStage};
use esp_hal::time::Duration;

/// How long the control loop may be silent before the chip resets.
pub const TIMEOUT_MS: u64 = 250;

/// The watchdog handle.
pub struct Watchdog {
    rtc: Rtc<'static>,
}

impl Watchdog {
    /// Take the RTC block. The watchdog is not running yet.
    pub fn new(rtc_timer: RTC_TIMER<'static>) -> Self {
        Self {
            rtc: Rtc::new(rtc_timer),
        }
    }

    /// Start it. From here on [`Watchdog::feed`] must be called more often than [`TIMEOUT_MS`].
    pub fn start(&mut self) {
        self.rtc
            .rwdt
            .set_timeout(RwdtStage::Stage0, Duration::from_millis(TIMEOUT_MS));
        self.rtc.rwdt.enable();
    }

    /// The control loop is alive.
    pub fn feed(&mut self) {
        self.rtc.rwdt.feed();
    }
}
