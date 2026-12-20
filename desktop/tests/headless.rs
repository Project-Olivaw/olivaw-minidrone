//! The headless check and the recorder, end to end against the simulated drone in wall time.
#![allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use mini_bench::headless::{self, Summary};
use mini_bench::record::{EVENTS_HEADER, Recorder, TELEMETRY_HEADER};
use mini_bench::session::Session;
use mini_bench::transport::simulated::{Bench, SimulatedDrone};
use mini_bench::transport::udp::UdpTransport;

#[test]
fn a_headless_run_hears_the_simulated_drone_and_records_it_without_spinning_anything() {
    let dir = std::env::temp_dir().join(format!("mini-bench-headless-{}", std::process::id()));
    let mut recorder = Recorder::create(&dir, "test").unwrap();
    let mut drone = SimulatedDrone::new(Arc::new(Mutex::new(Bench::default())));
    let summary = headless::run(&mut drone, Duration::from_millis(1500), Some(&mut recorder));
    assert!(summary.healthy(), "{summary:#?}");
    assert!(summary.frames >= 20 && summary.rate_hz() > 10.0, "{summary:#?}");
    assert_eq!(summary.info.unwrap().board, 255, "the simulated board says so");
    assert_eq!(drone.duty_permille(), [0; 4]);
    let text = summary.render();
    assert!(text.contains("result:      a drone answered"), "{text}");

    let telemetry = std::fs::read_to_string(recorder.telemetry_path()).unwrap();
    let events = std::fs::read_to_string(recorder.events_path()).unwrap();
    assert_eq!(telemetry.lines().next(), Some(TELEMETRY_HEADER));
    assert_eq!(telemetry.lines().count() as u64, summary.frames + 1);
    assert_eq!(events.lines().next(), Some(EVENTS_HEADER));
    assert!(events.contains(",sent,GetInfo"), "{events}");
    assert!(events.contains(",sent,Stop"), "a stop on the way out");
    assert!(events.contains(",log,"), "the firmware's log lines are kept");
    for forbidden in ["MotorTest", "PropsOff", "Arm", "Setpoint", "Calibrate"] {
        assert!(
            !events.contains(&format!(",sent,{forbidden}")),
            "{forbidden} was sent"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_headless_run_with_nobody_there_fails() {
    let nobody = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut link = UdpTransport::open(&nobody.local_addr().unwrap().to_string()).unwrap();
    let summary = headless::run(&mut link, Duration::from_millis(300), None);
    assert!(!summary.healthy());
    assert!(summary.render().contains("NO DRONE ANSWERED"));
    assert_eq!(Summary::of(&Session::new(), "x".into(), 0).rate_hz(), 0.0);
}
