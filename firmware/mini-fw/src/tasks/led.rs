//! The DevKit's LED says what the core is doing. Steady on means the motors may spin.
//!
//! | state        | LED                         |
//! |--------------|-----------------------------|
//! | calibrating  | fast blink (5 Hz)           |
//! | disarmed     | one short flash a second    |
//! | armed        | on                          |
//! | failsafe     | very fast blink (10 Hz)     |
//! | motor test   | on with a short gap a second|

use embassy_time::{Duration, Ticker};
use mini_board::Led;
use mini_core::State;

use crate::shared::{SharedCore, with_core};

/// Refresh the LED twenty times a second.
#[embassy_executor::task]
pub async fn run(core: &'static SharedCore, mut led: Led) {
    let mut ticker = Ticker::every(Duration::from_millis(50));
    let mut phase = 0u32;
    loop {
        ticker.next().await;
        phase = phase.wrapping_add(1);
        let on = match with_core(core, |c| c.state()) {
            State::Calibrating => phase % 4 < 2,
            State::Disarmed => phase.is_multiple_of(20),
            State::Armed => true,
            State::Failsafe => phase.is_multiple_of(2),
            State::MotorTest => !phase.is_multiple_of(20),
        };
        led.set(on);
    }
}
