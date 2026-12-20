//! # mini-fw: Olivaw Minidrone firmware (XW_Z1 V2.0 kit, classic ESP32 DevKit V1)
//!
//! A thin shell around [`mini_core::Core`]: `main` brings up the board, the scheduler, the IMU
//! and the radio, and spawns one task per concern (`tasks/`). Every decision (arming, failsafe,
//! the control law, the protocol, the bench motor test and its gate) lives in the host-tested core.
//!
//! Not flashed, not flown. See the status line in the repository README.

#![no_std]
#![no_main]

extern crate alloc;

mod config;
mod heap;
mod net;
mod shared;
mod tasks;

use core::cell::RefCell;

use embassy_executor::{SpawnError, SpawnToken, Spawner};
use embassy_sync::blocking_mutex::Mutex;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::rng::Rng;
use esp_hal::timer::timg::TimerGroup;
use mini_board::{BOARD_NAME, Board};
use mini_core::Core;
use mini_imu::{Config as ImuConfig, Error as ImuError, Mpu6500};
use static_cell::StaticCell;

use crate::shared::SharedCore;

esp_bootloader_esp_idf::esp_app_desc!();

static CORE: StaticCell<SharedCore> = StaticCell::new();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    esp_println::logger::init_logger_from_env();
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    heap::init();
    log::info!("olivaw-minidrone {} on {BOARD_NAME}", env!("CARGO_PKG_VERSION"));
    log::info!(
        "PROPELLERS OFF for every bench test. Motors stay off until armed or until a confirmed motor test."
    );

    let board = match Board::init(peripherals) {
        Ok(b) => b,
        Err(e) => {
            log::error!("board init failed: {e}");
            halt().await
        }
    };
    let timg0 = TimerGroup::new(board.radio.timg0);
    esp_rtos::start(timg0.timer0, board.radio.sw_int0);

    // The IMU: probe, then configure exactly as the simulator assumes (params.toml).
    let mut who_am_i = 0;
    let imu = match Mpu6500::probe(board.imu_spi).await {
        Ok(mut dev) => {
            who_am_i = dev.who_am_i();
            match dev.init(ImuConfig::BOARD, &mut embassy_time::Delay).await {
                Ok(()) => {
                    log::info!("imu: {} (WHO_AM_I {who_am_i:#04x}) on SPI", dev.chip().name());
                    Some(dev)
                }
                Err(e) => {
                    log::error!(
                        "imu: init failed {e:?}: MOSI or SCK does not reach the module (docs/12-troubleshooting.md)"
                    );
                    None
                }
            }
        }
        Err(ImuError::UnknownChip(v)) => {
            who_am_i = v;
            log::error!(
                "imu: WHO_AM_I read {v:#04x}, not an MPU-6500: the drone will not arm (docs/12-troubleshooting.md)"
            );
            None
        }
        Err(e) => {
            log::error!("imu: not found ({e:?}): the drone will not arm (docs/12-troubleshooting.md)");
            None
        }
    };

    let mac = esp_hal::efuse::base_mac_address();
    let mac_suffix = match mac.as_bytes() {
        [.., a, b] => [*a, *b],
        _ => [0; 2],
    };
    let ssid = net::ap_ssid(mac_suffix);
    let rng = Rng::new();
    let seed = (u64::from(rng.random()) << 32) | u64::from(rng.random());
    let net = net::init(board.radio.wifi, seed, &ssid)
        .map_err(|e| {
            log::error!("wifi: radio init failed ({e:?}): no Wi-Fi link; the USB bench link still works");
        })
        .ok();

    let core: &'static SharedCore = CORE.init_with(|| {
        let mut core = Core::new();
        core.set_identity(who_am_i, config::BOARD_CODE);
        Mutex::new(RefCell::new(core))
    });
    spawn(
        spawner,
        "control",
        tasks::control::run(core, board.motors, imu, board.battery, board.watchdog),
    );
    spawn(spawner, "led", tasks::led::run(core, board.led));
    spawn(spawner, "serial", tasks::serial::run(core, board.serial_rx));
    if let Some(net) = net {
        let [a, b, c, d] = mini_params::AP_IP;
        log::info!(
            "wifi: access point '{ssid}' (password '{}'), drone at {a}.{b}.{c}.{d}:{}",
            mini_params::AP_PASSWORD,
            mini_params::UDP_PORT
        );
        spawn(spawner, "net_stack", tasks::net_stack::run(net.runner));
        spawn(spawner, "dhcp_server", tasks::dhcp_server::run(net.stack));
        spawn(spawner, "link", tasks::link::run(core, net.stack, net.controller));
    }

    loop {
        Timer::after(Duration::from_secs(60)).await;
        if !shared::serial_active() {
            let (free, used) = heap::stats();
            log::info!("heap: {used} used / {free} free");
        }
    }
}

/// Spawn a task or say which one could not start.
fn spawn<S>(spawner: Spawner, name: &str, token: Result<SpawnToken<S>, SpawnError>) {
    match token {
        Ok(token) => spawner.spawn(token),
        Err(e) => log::error!("could not spawn task {name}: {e:?}"),
    }
}

/// Park forever after an unrecoverable init error. No motor pin was ever driven.
async fn halt() -> ! {
    loop {
        Timer::after(Duration::from_secs(60)).await;
    }
}
