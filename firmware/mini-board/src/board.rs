//! `Board::init`: peripherals in, typed parts out.

use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::peripherals::{FROM_CPU_INTR0, Peripherals, TIMG0, WIFI};

use crate::battery::Battery;
use crate::led::Led;
use crate::motors::MotorPins;
use crate::serial::SerialRx;
use crate::spi::ImuSpi;
use crate::watchdog::Watchdog;

/// Human-readable board name.
pub const BOARD_NAME: &str = "XW_Z1 V2.0 + ESP32 DevKit V1";

// The wiring below must match hardware/params.toml (the simulator, the schematics and the docs
// read that file). Change both together, and only after measuring the board.
const _: () = assert!(mini_params::MOTOR_GPIO[0] == 15); // PWM1, front right
const _: () = assert!(mini_params::MOTOR_GPIO[1] == 13); // PWM2, rear right
const _: () = assert!(mini_params::MOTOR_GPIO[2] == 12); // PWM3, rear left
const _: () = assert!(mini_params::MOTOR_GPIO[3] == 14); // PWM4, front left
const _: () = assert!(mini_params::SPI_GPIO[0] == 18);
const _: () = assert!(mini_params::SPI_GPIO[1] == 19);
const _: () = assert!(mini_params::SPI_GPIO[2] == 23);
const _: () = assert!(mini_params::SPI_GPIO[3] == 5);
const _: () = assert!(mini_params::LED_GPIO == 2);
const _: () = assert!(mini_params::VBAT_ADC_GPIO == 36);

/// Board bring-up failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoardError {
    /// LEDC timer or channel configuration was rejected.
    Pwm,
    /// SPI configuration was rejected.
    Spi,
    /// UART configuration was rejected.
    Serial,
}

impl core::fmt::Display for BoardError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Pwm => f.write_str("LEDC motor PWM configuration rejected"),
            Self::Spi => f.write_str("SPI bus configuration rejected"),
            Self::Serial => f.write_str("UART0 receive configuration rejected"),
        }
    }
}

/// Radio and scheduler peripherals handed back to the binary untouched.
pub struct Radio {
    /// Wi-Fi peripheral.
    pub wifi: WIFI<'static>,
    /// Timer group 0 (esp-rtos time base).
    pub timg0: TIMG0<'static>,
    /// Software interrupt 0 (esp-rtos context switches).
    pub sw_int0: FROM_CPU_INTR0<'static>,
}

/// Everything the firmware tasks need.
pub struct Board {
    /// The four motor outputs, not yet driven (see [`crate::motors::Motors::new`]).
    pub motors: MotorPins,
    /// The IMU on its SPI bus.
    pub imu_spi: ImuSpi,
    /// The DevKit's LED.
    pub led: Led,
    /// Battery voltage.
    pub battery: Battery,
    /// The receive half of the USB serial port (the transmit half is the log printer's).
    pub serial_rx: SerialRx,
    /// Resets the chip if the control loop stops.
    pub watchdog: Watchdog,
    /// Radio and scheduler peripherals.
    pub radio: Radio,
}

/// Drive a motor gate low and leave it so. The driver has no destructor in this esp-hal:
/// letting it go keeps the pin an output at low level, which is what is wanted here.
fn gate_low<'d>(pin: impl esp_hal::gpio::OutputPin + 'd) {
    let _low = Output::new(pin, Level::Low, OutputConfig::default());
}

impl Board {
    /// Split the peripherals along the board's wiring.
    ///
    /// The four gate pins are driven low before anything else. The 10 kOhm pull-downs (R2, R4,
    /// R6, R8) are not enough by themselves: GPIO14 and GPIO15 (front left, front right) come
    /// out of reset with their internal pull-up on, about 45 kOhm, which puts about 0.6 V on the
    /// gate, inside the AO3416's 0.4 to 1.1 V threshold band. Until this line runs, the ROM and
    /// the bootloader leave it that way: the front motors can twitch at every reset
    /// (`docs/derivations/07-mosfet-stage.md`). The pins stay low until the control task
    /// configures LEDC at zero duty.
    ///
    /// # Errors
    ///
    /// [`BoardError::Spi`] or [`BoardError::Serial`] if a bus rejects its configuration.
    pub fn init(mut p: Peripherals) -> Result<Self, BoardError> {
        gate_low(p.GPIO15.reborrow());
        gate_low(p.GPIO13.reborrow());
        gate_low(p.GPIO12.reborrow());
        gate_low(p.GPIO14.reborrow());
        let imu_spi = ImuSpi::new(
            p.SPI2,
            p.GPIO18.into(),
            p.GPIO19.into(),
            p.GPIO23.into(),
            p.GPIO5.into(),
        )?;
        let serial_rx = crate::serial::init(p.UART0, p.GPIO3.into())?;
        Ok(Self {
            motors: MotorPins {
                ledc: p.LEDC,
                pins: [p.GPIO15.into(), p.GPIO13.into(), p.GPIO12.into(), p.GPIO14.into()],
            },
            imu_spi,
            led: Led::new(p.GPIO2.into()),
            battery: Battery::new(p.ADC1, p.GPIO36),
            serial_rx,
            watchdog: Watchdog::new(p.RTC_TIMER),
            radio: Radio {
                wifi: p.WIFI,
                timg0: p.TIMG0,
                sw_int0: p.FROM_CPU_INTR0,
            },
        })
    }
}
