//! The safety contract, stop half: a stop is answered `Ok`, once per frame, in every state.
//! The ground stations repeat STOP until it is acknowledged, so an unanswered or refused stop
//! would leave them shouting at a drone that may already have obeyed. Never weaken these tests.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Bench, off};
use mini_core::{AckCode, Command, State};
use mini_params as p;
use mini_proto::{Reply, decode_reply, encode_command};

/// One bench in each state the supervisor can be in, plus the situations around them.
fn every_state() -> Vec<(&'static str, Bench)> {
    let fresh = Bench::new();
    assert_eq!(fresh.core.state(), State::Calibrating);

    let ready = Bench::ready();
    assert_eq!(ready.core.state(), State::Disarmed);

    let armed = Bench::armed(600);

    let mut failsafe = Bench::armed(600);
    failsafe.sticks = None;
    failsafe.run(p::LINK_TIMEOUT_MS + 100);
    assert_eq!(failsafe.core.state(), State::Failsafe);

    let mut testing = Bench::ready();
    testing.confirm_props_off();
    assert_eq!(testing.test(2, 150, 2000), AckCode::Ok);
    testing.run(100);
    assert_eq!(testing.core.state(), State::MotorTest);

    let mut gyro_cal = Bench::ready();
    assert_eq!(gyro_cal.send(Command::Calibrate { what: 1 }), AckCode::Ok);
    gyro_cal.run(100);

    let mut level_cal = Bench::ready();
    assert_eq!(level_cal.send(Command::Calibrate { what: 2 }), AckCode::Ok);
    level_cal.run(100);

    let mut blind = Bench::armed(600);
    blind.imu = None;

    let mut no_battery = Bench::ready();
    no_battery.vbat_mv = None;
    no_battery.run(100);

    vec![
        ("calibrating after boot", fresh),
        ("disarmed", ready),
        ("armed", armed),
        ("failsafe", failsafe),
        ("motor test", testing),
        ("gyro calibration running", gyro_cal),
        ("level calibration running", level_cal),
        ("armed, IMU dead", blind),
        ("no battery", no_battery),
    ]
}

#[test]
fn stop_is_acknowledged_ok_in_every_state() {
    for (name, mut b) in every_state() {
        assert_eq!(b.send(Command::Stop), AckCode::Ok, "{name}");
        assert_eq!(
            b.core.duty_permille(),
            [0; 4],
            "{name}: zero before the next tick"
        );
        assert!(off(&b.run(200)), "{name}: and it stays off");
        // and again, now that it is already stopped
        assert_eq!(b.send(Command::Stop), AckCode::Ok, "{name}: a second stop");
    }
}

#[test]
fn every_stop_frame_gets_its_own_acknowledgement() {
    for (name, mut b) in every_state() {
        // a ground station hammering STOP: 50 frames inside one control tick, the same
        // sequence number twice in a row included. None is dropped, coalesced or rate-limited.
        for k in 0..50u16 {
            let seq = 7000 + k / 2;
            let mut frame = [0u8; 16];
            let n = encode_command(seq, &Command::Stop, &mut frame);
            let mut reply = [0u8; 16];
            let len = b.core.handle_frame(b.now_ms, &frame[..n], &mut reply);
            assert!(len > 0, "{name}: stop {k} was not answered");
            match decode_reply(&reply[..len]).unwrap().1 {
                Reply::Ack(a) => {
                    assert_eq!(
                        (a.command_type, a.command_seq, a.code),
                        (0x03, seq, AckCode::Ok),
                        "{name}: stop {k}"
                    );
                }
                other => panic!("{name}: stop {k} was answered with {other:?}"),
            }
            assert_eq!(b.core.duty_permille(), [0; 4], "{name}");
        }
        assert!(off(&b.run(100)), "{name}");
    }
}
