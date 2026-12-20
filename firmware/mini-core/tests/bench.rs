//! The safety contract, bench half: the motor test, the "propellers are off" gate, the
//! calibrations and the run-time gains. Never weaken these tests.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Bench, Body, LEVEL, off, test};
use mini_core::{AckCode, Command, Outcome, ParamId, State};
use mini_params as p;
use mini_proto::{FLAG_GYRO_CALIBRATED, FLAG_LEVEL_CALIBRATED, FLAG_PROPS_OFF};

#[test]
fn a_motor_test_needs_the_propellers_confirmed_off() {
    let mut b = Bench::new();
    assert_eq!(b.send(test(0, 100, 500)), AckCode::PropsNotConfirmed);
    assert!(off(&b.run(600)));
    assert_eq!(b.core.telemetry().flags & FLAG_PROPS_OFF, 0);

    b.confirm_props_off();
    assert_ne!(b.core.telemetry().flags & FLAG_PROPS_OFF, 0);
    assert_eq!(b.send(test(0, 100, 500)), AckCode::Ok);
    assert_eq!(*b.run(100).last().unwrap(), [100, 0, 0, 0]);

    // taking the confirmation back stops the motor at once
    assert_eq!(b.send(Command::PropsOff { confirmed: false }), AckCode::Ok);
    assert_eq!(b.core.duty_permille(), [0; 4]);
    assert!(off(&b.run(100)));
    assert_eq!(b.send(test(0, 100, 500)), AckCode::PropsNotConfirmed);
}

#[test]
fn a_forged_confirmation_does_nothing() {
    let mut b = Bench::new();
    // a well-formed props-off frame with the wrong key and a good checksum
    let mut f = [0xD8, 0x07, 0x01, 0x00, 0x00, 0x00, 0x01, 0, 0];
    let crc = mini_proto::crc16(&f[..7]);
    f[7..].copy_from_slice(&crc.to_le_bytes());
    let mut reply = [0u8; 16];
    assert_eq!(b.core.handle_frame(b.now_ms, &f, &mut reply), 0);
    assert_eq!(b.send(test(0, 100, 500)), AckCode::PropsNotConfirmed);
}

#[test]
fn a_motor_test_is_one_motor_at_a_limited_duty_for_a_limited_time() {
    let mut b = Bench::new();
    b.confirm_props_off();
    assert_eq!(b.send(test(2, 150, 300)), AckCode::Ok);
    assert_eq!(b.core.state(), State::MotorTest);
    let d = b.run(280);
    assert!(d.iter().all(|m| *m == [0, 0, 150, 0]), "only the motor asked for");
    b.run(40);
    assert_eq!(b.core.duty_permille(), [0; 4]);

    // a huge duration is cut to the maximum (pings keep the session alive, as the desktop app does)
    assert_eq!(b.send(test(0, 100, 60_000)), AckCode::Ok);
    for _ in 0..p::MOTOR_TEST_MAX_MS / 500 {
        b.run(500);
        b.send(Command::Ping);
    }
    b.run(20);
    assert_eq!(b.core.duty_permille(), [0; 4]);

    let max = p::MOTOR_TEST_MAX_PERMILLE;
    assert_eq!(b.send(test(0, max, 100)), AckCode::Ok);
    b.send(Command::Stop);
    assert_eq!(
        b.send(test(0, max + 1, 100)),
        AckCode::BadValue,
        "more than the cap is refused, not clipped"
    );
    assert_eq!(
        b.send(test(4, 100, 100)),
        AckCode::BadValue,
        "there are four motors"
    );
    assert_eq!(b.send(test(0, 100, 0)), AckCode::BadValue);
    assert!(off(&b.run(100)), "a refused test moves nothing");
}

#[test]
fn a_new_test_replaces_the_running_one_so_two_motors_never_spin_together() {
    let mut b = Bench::new();
    b.confirm_props_off();
    b.send(test(0, 100, 1000));
    b.run(100);
    assert_eq!(b.send(test(3, 120, 1000)), AckCode::Ok);
    for d in b.run(200) {
        assert_eq!(d.iter().filter(|&&m| m > 0).count(), 1, "{d:?}");
        assert_eq!(d, [0, 0, 0, 120]);
    }
}

#[test]
fn a_motor_test_is_refused_when_armed_and_arming_is_refused_during_a_test() {
    let mut b = Bench::armed(400);
    assert_eq!(
        b.send(Command::PropsOff { confirmed: true }),
        AckCode::Armed,
        "armed means propellers"
    );
    assert_eq!(b.send(test(0, 100, 100)), AckCode::Armed);
    b.sticks = None;
    b.run(p::LINK_TIMEOUT_MS + 100);
    assert_eq!(b.core.state(), State::Failsafe);
    assert_eq!(b.send(test(0, 100, 100)), AckCode::Busy);

    let mut b = Bench::ready();
    b.confirm_props_off();
    b.send(test(0, 100, 1000));
    b.run(20);
    assert_eq!(b.send(Command::Arm), AckCode::Busy);
    assert_eq!(b.core.state(), State::MotorTest);
}

#[test]
fn arming_clears_the_confirmation() {
    let mut b = Bench::ready();
    b.confirm_props_off();
    assert_eq!(b.send(Command::Arm), AckCode::Ok);
    assert_eq!(b.core.telemetry().flags & FLAG_PROPS_OFF, 0);
    b.send(Command::Stop);
    b.run(20);
    assert_eq!(
        b.send(test(0, 100, 100)),
        AckCode::PropsNotConfirmed,
        "somebody may have fitted propellers to fly"
    );
}

#[test]
fn the_confirmation_expires_with_the_session() {
    let mut b = Bench::new();
    b.confirm_props_off();
    b.run(p::SESSION_TIMEOUT_MS - 100);
    assert_ne!(
        b.core.telemetry().flags & FLAG_PROPS_OFF,
        0,
        "still inside the session"
    );
    b.run(200);
    assert_eq!(
        b.core.telemetry().flags & FLAG_PROPS_OFF,
        0,
        "nobody is there any more"
    );
    assert_eq!(b.send(test(0, 100, 100)), AckCode::PropsNotConfirmed);

    // any valid frame keeps the session alive
    let mut b = Bench::new();
    b.confirm_props_off();
    for _ in 0..(2 * p::SESSION_TIMEOUT_MS) / 1000 {
        b.run(1000);
        b.send(Command::Ping);
    }
    assert_eq!(b.send(test(0, 100, 100)), AckCode::Ok);
}

#[test]
fn a_fresh_core_never_has_the_confirmation() {
    // "in this session": a reboot is a new session
    let b = Bench::new();
    assert_eq!(b.core.telemetry().flags & FLAG_PROPS_OFF, 0);
}

#[test]
fn a_gyro_calibration_can_be_asked_for_again() {
    let mut b = Bench::ready();
    assert_ne!(b.core.telemetry().flags & FLAG_GYRO_CALIBRATED, 0);
    // the drone warmed up: the gyro now reads a small constant rate at rest
    b.imu = Some(Body {
        gyro_rad_s: [0.03, -0.02, 0.01],
        ..LEVEL
    });
    b.run(200);
    assert!(
        b.core.telemetry().gyro_ddps[0] > 10,
        "the old bias no longer fits"
    );
    assert_eq!(b.send(Command::Calibrate { what: 1 }), AckCode::Ok);
    assert_eq!(b.core.state(), State::Calibrating);
    assert_eq!(b.send(Command::Arm), AckCode::Calibrating);
    assert_eq!(b.deferred(), None);
    b.run(p::GYRO_CALIBRATION_MS + 50);
    assert_eq!(b.deferred(), Some(AckCode::Ok));
    assert_eq!(b.deferred(), None, "reported once");
    assert_eq!(b.core.state(), State::Disarmed);
    assert!(b.core.telemetry().gyro_ddps.iter().all(|g| g.abs() <= 1));
}

#[test]
fn a_level_calibration_trims_the_accelerometer() {
    let mut b = Bench::new();
    b.sticks = Some(0);
    // the board sits 2 degrees nose up on the bench
    let tilt = 2.0_f32.to_radians();
    b.imu = Some(Body {
        accel_g: [tilt.sin(), 0.0, tilt.cos()],
        gyro_rad_s: [0.0; 3],
    });
    b.run(20);
    assert_eq!(
        b.send(Command::Calibrate { what: 2 }),
        AckCode::Calibrating,
        "the gyro comes first"
    );
    b.run(p::GYRO_CALIBRATION_MS + 500);
    let before = b.core.telemetry();
    assert!(
        (i32::from(before.rpy_cdeg[1]) + 200).abs() < 20,
        "pitch reads {} cdeg",
        before.rpy_cdeg[1]
    );
    assert_eq!(before.flags & FLAG_LEVEL_CALIBRATED, 0);

    assert_eq!(b.send(Command::Calibrate { what: 2 }), AckCode::Ok);
    assert_eq!(b.core.state(), State::Calibrating);
    b.run(p::ACCEL_CALIBRATION_MS + 20);
    assert_eq!(b.deferred(), Some(AckCode::Ok));
    b.run(3000); // the estimator follows the trimmed accelerometer
    let after = b.core.telemetry();
    assert!(
        after.rpy_cdeg[1].abs() < 20,
        "pitch reads {} cdeg",
        after.rpy_cdeg[1]
    );
    assert_ne!(after.flags & FLAG_LEVEL_CALIBRATED, 0);
    let Outcome::Param(trim) = b.outcome(Command::GetParam {
        id: ParamId::AccelTrimX,
    }) else {
        panic!("no parameter")
    };
    assert!((trim.value - tilt.sin()).abs() < 2e-3);
}

#[test]
fn a_level_calibration_refuses_a_tilted_or_moving_drone_and_keeps_the_old_trim() {
    let mut b = Bench::ready();
    let tilt = 15.0_f32.to_radians();
    b.imu = Some(Body {
        accel_g: [0.0, tilt.sin(), tilt.cos()],
        gyro_rad_s: [0.0; 3],
    });
    assert_eq!(b.send(Command::Calibrate { what: 2 }), AckCode::Ok);
    b.run(p::ACCEL_CALIBRATION_MS + 20);
    assert_eq!(b.deferred(), Some(AckCode::NotLevel));

    b.imu = Some(LEVEL);
    assert_eq!(b.send(Command::Calibrate { what: 2 }), AckCode::Ok);
    b.run(100);
    b.imu = Some(Body {
        gyro_rad_s: [0.5, 0.0, 0.0],
        ..LEVEL
    });
    b.run(20);
    assert_eq!(b.deferred(), Some(AckCode::Moving));
    let Outcome::Param(trim) = b.outcome(Command::GetParam {
        id: ParamId::AccelTrimY,
    }) else {
        panic!("no parameter")
    };
    assert_eq!(trim.value, 0.0);
    assert_eq!(b.send(Command::Calibrate { what: 9 }), AckCode::BadValue);
}

#[test]
fn nothing_can_be_changed_while_armed() {
    let mut b = Bench::armed(400);
    assert_eq!(b.send(Command::Calibrate { what: 1 }), AckCode::Armed);
    assert_eq!(b.send(Command::Calibrate { what: 2 }), AckCode::Armed);
    let set = Command::SetParam {
        id: ParamId::RateKp,
        value: p::RATE_KP,
    };
    assert_eq!(b.send(set), AckCode::Armed);
    assert_eq!(b.core.state(), State::Armed);
    // reading is always allowed
    assert!(matches!(
        b.outcome(Command::GetParam { id: ParamId::RateKp }),
        Outcome::Param(_)
    ));
    assert!(matches!(b.outcome(Command::GetInfo), Outcome::Info(_)));
}

#[test]
fn a_gain_can_be_changed_disarmed_inside_its_band_and_changes_the_flight() {
    let mut b = Bench::ready();
    let Outcome::Param(now) = b.outcome(Command::GetParam { id: ParamId::RateKp }) else {
        panic!("no parameter")
    };
    assert_eq!(now.value, p::RATE_KP);
    assert!((now.min - p::PARAM_SCALE_MIN * p::RATE_KP).abs() < 1e-3);
    let too_much = Command::SetParam {
        id: ParamId::RateKp,
        value: now.max * 1.1,
    };
    assert_eq!(b.send(too_much), AckCode::BadValue);
    let double = Command::SetParam {
        id: ParamId::RateKp,
        value: 2.0 * p::RATE_KP,
    };
    assert!(matches!(b.outcome(double), Outcome::Param(v) if v.value == 2.0 * p::RATE_KP));

    // the same disturbance now gets a stronger answer
    let disturbed = Body {
        gyro_rad_s: [0.5, 0.0, 0.0],
        ..LEVEL
    };
    let spread = |b: &mut Bench| {
        assert_eq!(b.send(Command::Arm), AckCode::Ok);
        b.sticks = Some(500);
        b.run(40);
        b.imu = Some(disturbed);
        let d = *b.run(4).last().unwrap();
        i32::from(d[0]) - i32::from(d[3]) // the right side pushes back against a roll to the right-side-down
    };
    let tuned = spread(&mut b);
    let designed = spread(&mut Bench::ready());
    assert!(tuned > designed + 10, "tuned {tuned}, designed {designed}");
}

#[test]
fn the_information_frame_says_what_the_limits_are() {
    let mut b = Bench::new();
    b.core.set_identity(0x70, 0);
    let Outcome::Info(i) = b.outcome(Command::GetInfo) else {
        panic!("no info")
    };
    assert_eq!(
        (i.proto, i.who_am_i, i.board),
        (mini_proto::PROTO_VERSION, 0x70, 0)
    );
    assert_eq!(i.motor_test_max_permille, p::MOTOR_TEST_MAX_PERMILLE);
    assert_eq!(u32::from(i.motor_test_max_ms), p::MOTOR_TEST_MAX_MS);
    assert_eq!(u32::from(i.loop_hz), p::LOOP_HZ);
}

#[test]
fn telemetry_carries_the_raw_counts_and_the_body_frame_values() {
    let mut b = Bench::ready();
    let tilt = 5.0_f32.to_radians();
    b.imu = Some(Body {
        accel_g: [-tilt.sin(), 0.0, tilt.cos()],
        gyro_rad_s: [0.0; 3],
    }); // nose down
    b.run(20);
    let t = b.core.telemetry();
    // body x is chip y (the module is turned a quarter turn): the raw counts show it
    assert!(
        t.raw_accel[1] < -300 && t.raw_accel[0].abs() < 5,
        "{:?}",
        t.raw_accel
    );
    assert!(
        t.accel_mg[0] < -80 && t.accel_mg[1].abs() < 3 && (t.accel_mg[2] - 996).abs() < 5,
        "{:?}",
        t.accel_mg
    );
    assert_eq!(t.vbat_mv, 3900);
}
