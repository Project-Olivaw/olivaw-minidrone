//! The 500 Hz control loop: read the IMU, tick the core, write the four duties, feed the
//! watchdog. The core decides everything; this task only moves numbers.

use embassy_time::{Duration, Instant, Ticker};
use mini_board::{Battery, ImuSpi, MotorPins, Motors, Watchdog};
use mini_core::{Inputs, battery};
use mini_imu::Mpu6500;

use crate::config;
use crate::shared::{SharedCore, now_ms, with_core};

/// Owns the motors, the IMU, the battery input and the watchdog.
#[embassy_executor::task]
pub async fn run(
    core: &'static SharedCore,
    pins: MotorPins,
    mut imu: Option<Mpu6500<ImuSpi>>,
    mut battery: Battery,
    mut watchdog: Watchdog,
) {
    let mut motors = match Motors::new(pins) {
        Ok(m) => m,
        Err(e) => {
            log::error!("control: {e}: motors disabled");
            return;
        }
    };
    motors.stop();
    log::info!(
        "control: 4 motors on LEDC ({} Hz, {} bit), off until armed",
        mini_params::MOTOR_PWM_HZ,
        mini_params::MOTOR_PWM_BITS
    );
    watchdog.start();

    let mut ticker = Ticker::every(Duration::from_micros(mini_params::LOOP_PERIOD_US));
    let mut tick = 0u32;
    let mut raw_mean: Option<u32> = None; // battery code, scaled by 16 for the running mean
    let mut vbat_mv = None;
    let mut imu_errors = 0u32;
    let mut last = Instant::now();
    let (mut worst_period_us, mut worst_work_us) = (0u64, 0u64);
    let mut frame_period_us = 0u64;
    let mut next_log = Instant::now() + Duration::from_secs(config::TIMING_LOG_EVERY_S);
    loop {
        ticker.next().await;
        let start = Instant::now();
        let period_us = start.duration_since(last).as_micros();
        worst_period_us = worst_period_us.max(period_us);
        frame_period_us = frame_period_us.max(period_us);
        last = start;
        watchdog.feed();

        let sample = match imu.as_mut() {
            Some(dev) => match dev.read().await {
                Ok(raw) => Some(raw),
                Err(_) => {
                    imu_errors += 1;
                    if imu_errors.is_power_of_two() {
                        log::warn!("control: IMU read failed ({imu_errors} so far)");
                    }
                    None
                }
            },
            None => None,
        };
        if tick.is_multiple_of(config::BATTERY_EVERY_TICKS)
            && let Some(raw) = battery.read_raw()
        {
            let scaled = u32::from(raw) * 16;
            let mean = raw_mean.map_or(scaled, |m| {
                m - m / config::BATTERY_SMOOTHING + scaled / config::BATTERY_SMOOTHING
            });
            raw_mean = Some(mean);
            vbat_mv = Some(battery::reading((mean / 16) as u16).vbat_mv);
        }
        tick = tick.wrapping_add(1);

        let duty = with_core(core, |c| {
            c.tick(&Inputs {
                now_ms: now_ms(),
                imu: sample,
                vbat_mv,
            })
        });
        motors.write(duty);

        let work_us = Instant::now().duration_since(start).as_micros();
        worst_work_us = worst_work_us.max(work_us);
        with_core(core, |c| c.set_timing_us(work_us as u32, frame_period_us as u32));
        if tick.is_multiple_of(mini_params::LOOP_HZ / mini_params::SERIAL_TELEMETRY_HZ) {
            frame_period_us = 0; // "the longest gap since the last telemetry frame"
        }
        if start >= next_log {
            if !crate::shared::serial_active() {
                log::info!(
                    "control: worst period {worst_period_us} us (nominal {}), worst tick {worst_work_us} us, battery {vbat_mv:?} mV",
                    mini_params::LOOP_PERIOD_US
                );
            }
            (worst_period_us, worst_work_us) = (0, 0);
            next_log = start + Duration::from_secs(config::TIMING_LOG_EVERY_S);
        }
    }
}
