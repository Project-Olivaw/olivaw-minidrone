//! Four brushed coreless motors, each on a low-side AO3416 MOSFET, driven by the LEDC:
//! one low-speed timer at `MOTOR_PWM_HZ` (20 kHz) with 10-bit duty, channels 0 to 3 for M1 to M4.
//!
//! Why 20 kHz and not the vendor firmware's 78 kHz: `docs/derivations/07-mosfet-stage.md`.
//! The AO3416 has a 1.8 kOhm gate resistor inside and takes about 6 us to turn off; at 78 kHz
//! (a 12.8 us period) that is half the period. 20 kHz is above hearing and leaves the turn-off
//! at 12 percent of the period. It is one constant in `hardware/params.toml`.
//!
//! Duty 0 is a gate held low: motor off. The chip's LEDC keeps generating the last duty on its
//! own, which is why the control task feeds a watchdog (`watchdog.rs`): a stuck firmware must
//! not leave the motors running.

use esp_hal::gpio::{AnyPin, DriveMode};
use esp_hal::ledc::channel::{self, ChannelHW as _, ChannelIFace as _};
use esp_hal::ledc::timer::{self, TimerIFace as _};
use esp_hal::ledc::{LSGlobalClkSource, Ledc, LowSpeed};
use esp_hal::peripherals::LEDC;
use esp_hal::time::Rate;
use mini_params::{MOTOR_PWM_BITS, MOTOR_PWM_HZ};
use static_cell::StaticCell;

use crate::board::BoardError;

/// Motor count.
pub const MOTOR_COUNT: usize = 4;
/// Duty for a gate that is always high.
pub const DUTY_MAX: u32 = (1 << MOTOR_PWM_BITS) - 1;

const _: () = assert!(MOTOR_PWM_BITS == 10, "the timer below is configured for 10 bits");

/// Thousandths to LEDC ticks.
pub const fn permille_to_duty(permille: u16) -> u32 {
    let p = if permille > 1000 { 1000 } else { permille as u32 };
    (p * DUTY_MAX + 500) / 1000
}

/// The LEDC block and the four gate pins, not yet configured.
pub struct MotorPins {
    /// LED PWM controller.
    pub ledc: LEDC<'static>,
    /// Gate pins, M1 to M4.
    pub pins: [AnyPin<'static>; MOTOR_COUNT],
}

type Pwm = channel::Channel<'static, LowSpeed>;

/// The configured outputs. Off at start.
pub struct Motors {
    channels: [Pwm; MOTOR_COUNT],
    last: [u32; MOTOR_COUNT],
}

static TIMER0: StaticCell<timer::Timer<'static, LowSpeed>> = StaticCell::new();

impl Motors {
    /// Configure timer 0 and the four channels at duty 0.
    ///
    /// # Errors
    ///
    /// [`BoardError::Pwm`] if LEDC rejects the configuration (or this is called twice).
    pub fn new(p: MotorPins) -> Result<Self, BoardError> {
        let mut ledc = Ledc::new(p.ledc);
        ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
        let timer = TIMER0
            .try_init(ledc.timer::<LowSpeed>(timer::Number::Timer0))
            .ok_or(BoardError::Pwm)?;
        timer
            .configure(timer::config::Config {
                duty: timer::config::Duty::Duty10Bit,
                clock_source: timer::LSClockSource::APBClk,
                frequency: Rate::from_hz(MOTOR_PWM_HZ),
            })
            .map_err(|_| BoardError::Pwm)?;
        let timer: &'static timer::Timer<'static, LowSpeed> = timer;
        let [m1, m2, m3, m4] = p.pins;
        let channels = [
            ledc.channel::<LowSpeed>(channel::Number::Channel0, m1),
            ledc.channel::<LowSpeed>(channel::Number::Channel1, m2),
            ledc.channel::<LowSpeed>(channel::Number::Channel2, m3),
            ledc.channel::<LowSpeed>(channel::Number::Channel3, m4),
        ];
        let mut motors = Self {
            channels,
            last: [0; MOTOR_COUNT],
        };
        for ch in &mut motors.channels {
            ch.configure(channel::config::Config {
                timer,
                duty_pct: 0,
                drive_mode: DriveMode::PushPull,
            })
            .map_err(|_| BoardError::Pwm)?;
        }
        Ok(motors)
    }

    /// Write the four duties, in thousandths, M1 to M4.
    pub fn write(&mut self, duty_permille: [u16; MOTOR_COUNT]) {
        for ((ch, last), permille) in self.channels.iter().zip(&mut self.last).zip(duty_permille) {
            let duty = permille_to_duty(permille);
            if duty != *last {
                ch.set_duty_hw(duty);
                *last = duty;
            }
        }
    }

    /// All four off.
    pub fn stop(&mut self) {
        self.write([0; MOTOR_COUNT]);
    }
}
