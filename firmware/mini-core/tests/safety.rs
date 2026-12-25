//! The safety contract, flying half. Safe means all four motors at zero duty. Never weaken
//! these tests: if one fails, the firmware is wrong, not the test.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Bench, Body, LEVEL, TICK_MS, off};
use mini_core::{AckCode, Command, Reason, State};
use mini_params as p;

/// The longest a failsafe may keep a motor turning when nothing is felt on the way down.
const FAILSAFE_MS: u32 = p::FAILSAFE_DESCENT_MS + p::FAILSAFE_RAMP_MS;

#[test]
fn boots_disarmed_with_the_motors_off() {
    let mut b = Bench::new();
    assert_eq!(b.core.duty_permille(), [0; 4]);
    assert_eq!(b.core.state(), State::Calibrating);
    b.sticks = Some(800); // a ground station already shouting full throttle changes nothing
    assert!(off(&b.run(5000)));
    assert_eq!(b.core.state(), State::Disarmed);
    assert_eq!(b.core.telemetry().reason, Reason::Boot);
}

#[test]
fn arming_is_refused_until_every_condition_holds() {
    let mut b = Bench::new();
    b.sticks = Some(0);
    b.run(200);
    assert_eq!(b.send(Command::Arm), AckCode::Calibrating);
    b.run(p::GYRO_CALIBRATION_MS);

    b.sticks = None;
    b.run(p::LINK_TIMEOUT_MS + 50);
    assert_eq!(b.send(Command::Arm), AckCode::NoSetpoint);

    b.sticks = Some(p::ARM_THROTTLE_PERMILLE + 1);
    b.run(100);
    assert_eq!(b.send(Command::Arm), AckCode::ThrottleHigh);
    b.sticks = Some(0);
    b.run(100);

    b.imu = Some(Body {
        gyro_rad_s: [0.0, 0.0, 2.0 * p::ARM_STILL_RAD_S],
        ..LEVEL
    });
    b.run(20);
    assert_eq!(b.send(Command::Arm), AckCode::Moving);
    b.imu = Some(LEVEL);
    b.run(20);

    b.vbat_mv = Some(p::BATTERY_ARM_MV - 1);
    b.run(20);
    assert_eq!(b.send(Command::Arm), AckCode::BatteryLow);
    // USB power only: nothing is measured on the divider, and there is nothing to fly on
    b.vbat_mv = Some(p::BATTERY_PRESENT_MV - 1);
    b.run(20);
    assert_eq!(b.send(Command::Arm), AckCode::BatteryLow);
    b.vbat_mv = None;
    b.run(20);
    assert_eq!(b.send(Command::Arm), AckCode::BatteryLow);
    b.vbat_mv = Some(3900);

    b.imu = None;
    b.run(TICK_MS * (p::IMU_FAULT_TICKS + 1));
    assert_eq!(b.send(Command::Arm), AckCode::ImuFault);
    b.imu = Some(LEVEL);

    assert!(off(&b.run(100)), "no refused attempt may have moved a motor");
    assert_eq!(b.send(Command::Arm), AckCode::Ok);
    assert_eq!(b.core.state(), State::Armed);
}

#[test]
fn arming_is_refused_when_not_level() {
    let mut b = Bench::new();
    b.sticks = Some(0);
    let tilt = (2.0 * p::ARM_LEVEL_RAD).sin_cos();
    b.imu = Some(Body {
        accel_g: [0.0, tilt.0, tilt.1],
        gyro_rad_s: [0.0; 3],
    }); // resting on a slope
    b.run(p::GYRO_CALIBRATION_MS + 100);
    assert_eq!(b.send(Command::Arm), AckCode::NotLevel);
    assert!(off(&b.run(100)));
}

#[test]
fn armed_with_the_throttle_down_keeps_the_motors_off() {
    let mut b = Bench::armed(0);
    assert!(off(&b.run(500)));
    b.sticks = Some(p::MOTOR_STOP_PERMILLE - 1);
    assert!(off(&b.run(500)));
    b.sticks = Some(400);
    let d = b.run(100);
    assert!(d.last().unwrap().iter().all(|&m| m > 0 && m <= 1000));
}

#[test]
fn stop_always_works_and_takes_effect_at_once() {
    // armed and flying
    let mut b = Bench::armed(600);
    assert!(b.core.duty_permille().iter().all(|&m| m > 0));
    assert_eq!(b.send(Command::Stop), AckCode::Ok);
    assert_eq!(b.core.duty_permille(), [0; 4], "zero before the next tick");
    assert!(
        off(&b.run(1000)),
        "and it stays off although setpoints keep arriving"
    );
    assert_eq!(
        (b.core.state(), b.core.telemetry().reason),
        (State::Disarmed, Reason::Command)
    );

    // in failsafe
    let mut b = Bench::armed(600);
    b.sticks = None;
    b.run(p::LINK_TIMEOUT_MS + 100);
    assert_eq!(b.core.state(), State::Failsafe);
    b.send(Command::Stop);
    assert_eq!(b.core.duty_permille(), [0; 4]);
    assert!(off(&b.run(100)));

    // in a motor test
    let mut b = Bench::new();
    b.confirm_props_off();
    assert_eq!(b.test(1, 200, 2000), AckCode::Ok);
    assert_eq!(*b.run(100).last().unwrap(), [0, 200, 0, 0]);
    b.send(Command::Stop);
    assert_eq!(b.core.duty_permille(), [0; 4]);
    assert!(off(&b.run(100)));

    // and over the wire, with the IMU dead
    let mut b = Bench::armed(600);
    b.imu = None;
    let mut frame = [0u8; 16];
    let n = mini_proto::encode_command(1, &Command::Stop, &mut frame);
    let mut reply = [0u8; 16];
    assert!(b.core.handle_frame(b.now_ms, &frame[..n], &mut reply) > 0);
    assert_eq!(b.core.duty_permille(), [0; 4]);
    assert!(off(&b.run(100)));
}

#[test]
fn link_loss_levels_ramps_down_and_disarms() {
    let mut b = Bench::armed(600);
    b.sticks = None;
    let before = b.run(p::LINK_TIMEOUT_MS - 20);
    assert_eq!(b.core.state(), State::Armed, "a short gap is not a link loss");
    assert!(before.last().unwrap().iter().all(|&m| m > 0));

    let ramp = b.run(FAILSAFE_MS + 40 + 2 * TICK_MS);
    let sums: Vec<u32> = ramp
        .iter()
        .map(|d| d.iter().map(|&m| u32::from(m)).sum())
        .collect();
    assert!(sums.windows(2).all(|w| w[1] <= w[0] + 8), "thrust only goes down");
    assert_eq!(*sums.last().unwrap(), 0);
    assert_eq!(
        (b.core.state(), b.core.telemetry().reason),
        (State::Disarmed, Reason::LinkLoss)
    );

    // the link coming back does not restart the motors: arming is a decision
    b.sticks = Some(600);
    assert!(off(&b.run(500)));
}

#[test]
fn a_link_that_returns_during_the_ramp_does_not_cancel_it() {
    let mut b = Bench::armed(600);
    b.sticks = None;
    b.run(p::LINK_TIMEOUT_MS + 100);
    assert_eq!(b.core.state(), State::Failsafe);
    b.sticks = Some(900);
    b.run(FAILSAFE_MS);
    assert_eq!(b.core.state(), State::Disarmed);
    assert!(off(&b.run(200)));
}

#[test]
fn pings_alone_do_not_keep_an_armed_drone_flying() {
    // only setpoints are a heartbeat: a ground station that still talks but lost its sticks is a lost link
    let mut b = Bench::armed(600);
    b.sticks = None;
    for _ in 0..(p::LINK_TIMEOUT_MS + 100) / 20 {
        assert_eq!(b.send(Command::Ping), AckCode::Ok);
        b.run(20);
    }
    assert_eq!(b.core.state(), State::Failsafe);
}

#[test]
fn a_tilt_past_the_limit_cuts_the_motors() {
    let mut b = Bench::armed(600);
    // rolling at 4 rad/s: past the limit in about 0.3 s
    b.imu = Some(Body {
        gyro_rad_s: [4.0, 0.0, 0.0],
        ..LEVEL
    });
    b.run(500);
    assert_eq!(b.core.duty_permille(), [0; 4]);
    assert_eq!(
        (b.core.state(), b.core.telemetry().reason),
        (State::Disarmed, Reason::Tilt)
    );
    b.imu = Some(LEVEL);
    assert!(off(&b.run(500)));
}

#[test]
fn a_lost_imu_cuts_the_motors() {
    let mut b = Bench::armed(600);
    b.imu = None;
    let d = b.run(TICK_MS * (p::IMU_FAULT_TICKS + 1));
    assert_eq!(*d.last().unwrap(), [0; 4]);
    // disarmed; telemetry calls it "calibrating" (not ready to arm) until the IMU answers again
    assert_eq!(
        (b.core.state(), b.core.telemetry().reason),
        (State::Calibrating, Reason::ImuFault)
    );
    b.imu = Some(LEVEL);
    assert!(
        off(&b.run(500)),
        "the IMU coming back does not restart the motors"
    );
    assert_eq!(b.core.state(), State::Disarmed);
}

#[test]
fn a_flat_battery_brings_it_down() {
    let mut b = Bench::armed(600);
    b.vbat_mv = Some(p::BATTERY_CRITICAL_MV - 1);
    b.run(500);
    assert_eq!(
        b.core.state(),
        State::Armed,
        "a short sag under load is not a flat battery"
    );
    assert!(
        b.core.telemetry().flags & mini_proto::FLAG_BATTERY_LOW != 0,
        "but it is a warning"
    );
    b.run(600 + FAILSAFE_MS + 20);
    assert_eq!(
        (b.core.state(), b.core.telemetry().reason),
        (State::Disarmed, Reason::Battery)
    );
    assert_eq!(b.core.duty_permille(), [0; 4]);
}

#[test]
fn a_battery_reading_that_disappears_brings_it_down() {
    let mut b = Bench::armed(600);
    b.vbat_mv = None;
    b.run(500);
    assert_eq!(
        b.core.state(),
        State::Armed,
        "a few lost readings are not a lost battery"
    );
    b.run(600);
    assert_eq!(
        (b.core.state(), b.core.telemetry().reason),
        (State::Failsafe, Reason::Battery)
    );
    b.run(FAILSAFE_MS);
    assert_eq!(b.core.duty_permille(), [0; 4]);
}

#[test]
fn low_means_at_rest_what_arming_needs_and_in_the_air_that_it_is_time_to_land() {
    let low = |b: &Bench| b.core.telemetry().flags & mini_proto::FLAG_BATTERY_LOW != 0;
    let mut b = Bench::armed(600);
    b.vbat_mv = Some(p::BATTERY_ARM_MV - 100);
    b.run(20);
    assert!(!low(&b), "a pack in use reads lower than at rest");
    b.vbat_mv = Some(p::BATTERY_LOW_MV - 1);
    b.run(20);
    assert!(low(&b));
    b.send(Command::Stop);
    b.vbat_mv = Some(p::BATTERY_ARM_MV - 1);
    b.run(20);
    assert!(low(&b), "it would not arm again");
}

fn share(d: &[u16; 4]) -> f32 {
    d.iter().map(|&m| f32::from(m)).sum()
}

#[test]
fn the_failsafe_never_gives_more_than_the_pilot_gave() {
    // whatever it learned before, whatever the accelerometer says, and whatever the stick was at the end
    for (hover, last) in [(600, 600), (600, 450), (450, 900), (900, 420), (1000, 100)] {
        for up in [0.2, 0.9, 1.0, 1.3, 1.9] {
            let mut b = Bench::armed(hover);
            b.run(3000);
            b.sticks = Some(last);
            b.run(60);
            let given = share(&b.core.duty_permille());
            b.sticks = None;
            b.imu = Some(Body {
                accel_g: [0.0, 0.0, up],
                gyro_rad_s: [0.0; 3],
            });
            b.run(p::LINK_TIMEOUT_MS + 40);
            assert_eq!(b.core.state(), State::Failsafe);
            let way = b.run(p::DESCENT_BRAKE_MAX_MS + FAILSAFE_MS + 20);
            assert!(way.iter().all(|d| share(d) <= given + 8.0), "{hover} {last} {up}");
            assert_eq!(
                b.core.state(),
                State::Disarmed,
                "and it ends: {hover} {last} {up}"
            );
        }
    }
}

#[test]
fn the_floor_ends_the_way_down() {
    let mut b = Bench::armed(600);
    b.sticks = None;
    b.run(p::LINK_TIMEOUT_MS + 1000);
    assert_eq!(b.core.state(), State::Failsafe);
    b.imu = Some(Body {
        accel_g: [0.0, 0.0, p::TOUCHDOWN_G + 0.5],
        gyro_rad_s: [0.0; 3],
    });
    b.run(TICK_MS);
    b.imu = Some(LEVEL);
    b.run(p::FAILSAFE_RAMP_MS + 10);
    assert_eq!(b.core.state(), State::Disarmed);
    assert_eq!(b.core.duty_permille(), [0; 4]);
}

#[test]
fn on_the_floor_or_on_the_rig_a_lost_link_stops_the_motors_at_once() {
    let mut b = Bench::armed(p::RIG_THROTTLE_CAP_PERMILLE);
    b.run(3000);
    b.sticks = None;
    b.run(p::LINK_TIMEOUT_MS + 40 + p::FAILSAFE_RAMP_MS);
    assert_eq!(b.core.state(), State::Disarmed, "a throttle that carries nothing");
}

#[test]
fn waiting_on_the_floor_does_not_wind_up_a_kick() {
    // a sensor 0.02 g off sees a tilt that no motor can correct while the feet are on the floor
    let off_level = Body {
        accel_g: [0.0, 0.02, 1.0],
        gyro_rad_s: [0.0; 3],
    };
    let sides = |d: &[u16; 4]| (i32::from(d[2] + d[3]) - i32::from(d[0] + d[1])).abs();
    let start = |wait_ms: u32, cap: u16| {
        let mut b = Bench::new();
        b.imu = Some(off_level);
        b.sticks = Some(0);
        b.run(p::GYRO_CALIBRATION_MS + 3000);
        assert_eq!(b.send(Command::Arm), AckCode::Ok);
        assert_eq!(b.send(Command::ThrottleCap { permille: cap }), AckCode::Ok);
        b.sticks = Some(500);
        b.run(wait_ms);
        assert_eq!(b.send(Command::ThrottleCap { permille: 1000 }), AckCode::Ok);
        b.sticks = Some(700); // take-off
        sides(b.run(60).last().unwrap())
    };
    let at_once = start(20, 1000);
    for cap in [1000, p::RIG_THROTTLE_CAP_PERMILLE] {
        let after_waiting = start(8000, cap);
        assert!(
            (after_waiting - at_once).abs() <= 8,
            "{at_once} permille of difference at once, {after_waiting} after 8 s with a cap of {cap}"
        );
    }
}

#[test]
fn the_throttle_cap_holds() {
    let mut capped = Bench::armed(0);
    let cap = p::RIG_THROTTLE_CAP_PERMILLE;
    assert_eq!(capped.send(Command::ThrottleCap { permille: cap }), AckCode::Ok);
    assert_eq!(
        capped.send(Command::ThrottleCap { permille: 1001 }),
        AckCode::BadValue
    );
    capped.sticks = Some(1000);
    let mut reference = Bench::armed(cap);
    assert_eq!(capped.run(300).last(), reference.run(300).last());
}

#[test]
fn damaged_and_forged_frames_do_nothing() {
    let mut b = Bench::ready();
    let mut frame = [0u8; 16];
    let n = mini_proto::encode_command(1, &Command::Arm, &mut frame);
    let mut reply = [0u8; 16];
    let mut bad = frame;
    bad[5] ^= 0x40; // one bit of the key
    assert_eq!(b.core.handle_frame(b.now_ms, &bad[..n], &mut reply), 0);
    assert_eq!(b.core.handle_frame(b.now_ms, &frame[..n - 1], &mut reply), 0);
    assert_eq!(b.core.handle_frame(b.now_ms, b"arm please", &mut reply), 0);
    assert_eq!((b.core.state(), b.core.bad_frames()), (State::Disarmed, 3));
    assert!(b.core.handle_frame(b.now_ms, &frame[..n], &mut reply) > 0);
    assert_eq!(b.core.state(), State::Armed);
}

#[test]
fn duties_stay_in_range_whatever_the_imu_says() {
    let mut b = Bench::armed(1000);
    for k in 0..400u32 {
        let wild = ((k * 37 % 21) as f32 - 10.0) * 0.3;
        b.imu = Some(Body {
            accel_g: [wild, -wild, 1.0],
            gyro_rad_s: [wild, wild * 0.5, -wild],
        });
        for d in b.run(TICK_MS) {
            assert!(d.iter().all(|&m| m <= 1000), "{d:?}");
        }
    }
}

#[test]
fn the_motors_answer_a_tilt_in_the_right_direction() {
    // derivations/02: left side up (positive roll) must be answered by more thrust on the right
    // pair (M1 front right, M2 rear right) and less on the left; nose down (positive pitch) by
    // more on the front pair (M1, M4).
    let mut b = Bench::armed(500);
    let roll = 0.1_f32;
    b.imu = Some(Body {
        accel_g: [0.0, roll.sin(), roll.cos()],
        gyro_rad_s: [0.0; 3],
    });
    let d = *b.run(400).last().unwrap();
    assert!(d[0] > d[3] && d[1] > d[2], "roll: {d:?}");

    let mut b = Bench::armed(500);
    let pitch = 0.1_f32;
    b.imu = Some(Body {
        accel_g: [-pitch.sin(), 0.0, pitch.cos()],
        gyro_rad_s: [0.0; 3],
    });
    let d = *b.run(400).last().unwrap();
    assert!(d[0] > d[1] && d[3] > d[2], "pitch: {d:?}");

    // spinning counter-clockwise (positive yaw rate) with a zero yaw setpoint: the
    // counter-clockwise propellers (M1, M3) speed up, their reaction turns the body clockwise
    let mut b = Bench::armed(500);
    b.imu = Some(Body {
        gyro_rad_s: [0.0, 0.0, 1.0],
        ..LEVEL
    });
    let d = *b.run(100).last().unwrap();
    assert!(d[0] > d[1] && d[2] > d[3], "yaw: {d:?}");
}
