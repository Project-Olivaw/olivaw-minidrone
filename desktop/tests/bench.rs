//! The session and the wizard against the simulated drone: the firmware's own core answering
//! real frames through the real serial framing. No window, no port.
#![allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use mini_bench::session::{Link, Refusal, Session};
use mini_bench::transport::Transport;
use mini_bench::transport::simulated::{Bench, SharedBench, SimulatedDrone};
use mini_bench::wizard::{self, Position, Snapshot, Spin, Step, Verdict, Wizard};
use mini_proto::{AckCode, FLAG_GYRO_CALIBRATED, FLAG_LEVEL_CALIBRATED, ParamId, State};

struct Rig {
    drone: SimulatedDrone,
    session: Session,
    bench: SharedBench,
    now_ms: u64,
}

impl Rig {
    fn new() -> Self {
        let bench: SharedBench = Arc::new(Mutex::new(Bench::default()));
        Self {
            drone: SimulatedDrone::new(bench.clone()),
            session: Session::new(),
            bench,
            now_ms: 0,
        }
    }

    /// Run the app's loop for `ms` of simulated time, 20 ms a frame.
    fn run(&mut self, ms: u64) {
        for _ in 0..ms / 20 {
            self.now_ms += 20;
            self.session.tick(self.now_ms);
            for frame in self.session.take_outbox() {
                self.drone.send(&frame);
            }
            self.drone.advance(20);
            for event in self.drone.poll_wire() {
                self.session.on_event(self.now_ms, event);
            }
        }
    }

    fn snapshot(&self) -> Snapshot {
        self.session.snapshot()
    }

    fn set(&self, f: impl FnOnce(&mut Bench)) {
        f(&mut self.bench.lock().unwrap());
    }
}

#[test]
fn the_link_comes_up_and_the_drone_says_what_it_is() {
    let mut r = Rig::new();
    assert_eq!(r.session.link(0), Link::Waiting);
    r.run(3000);
    assert_eq!(r.session.link(r.now_ms), Link::Live);
    let info = r.session.info.expect("the information frame");
    assert_eq!((info.who_am_i, info.board, info.loop_hz), (0x70, 255, 500));
    assert!(
        r.session.params.iter().all(Option::is_some),
        "every gain and trim was read"
    );
    let t = r.session.telemetry.unwrap();
    assert_eq!(t.state, State::Disarmed);
    assert_ne!(t.flags & FLAG_GYRO_CALIBRATED, 0);
    assert!(
        r.session.log.iter().any(|l| l.contains("PROPELLERS OFF")),
        "log text comes through beside the frames"
    );
    assert!(r.session.frames > 50);
}

#[test]
fn a_motor_test_is_gated_in_the_app_and_in_the_drone() {
    let mut r = Rig::new();
    assert_eq!(r.session.motor_test(0, 0, 100, 500), Err(Refusal::NoLink));
    r.run(2500);
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 100, 500),
        Err(Refusal::PropsNotConfirmed)
    );
    r.run(200);
    assert_eq!(r.drone.duty_permille(), [0; 4]);

    r.session.set_props_off(true);
    r.run(200);
    assert!(
        r.session.props_off_confirmed(),
        "the drone, not the checkbox, says it stands"
    );
    let cap = r.session.duty_cap_permille();
    assert_eq!(cap, mini_params::MOTOR_TEST_MAX_PERMILLE);
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, cap + 1, 500),
        Err(Refusal::OutOfRange)
    );
    assert_eq!(
        r.session.motor_test(r.now_ms, 4, 100, 500),
        Err(Refusal::OutOfRange)
    );
    assert_eq!(r.session.motor_test(r.now_ms, 2, 120, 500), Ok(()));
    r.run(200);
    assert_eq!(r.drone.duty_permille(), [0, 0, 120, 0]);
    assert_eq!(r.session.telemetry.unwrap().state, State::MotorTest);
    assert_eq!(r.session.acks.back(), Some(&("motor test", AckCode::Ok)));

    r.session.stop(r.now_ms);
    r.run(40);
    assert_eq!(r.drone.duty_permille(), [0; 4], "STOP");

    // unticking the box takes the confirmation back in the drone
    r.session.set_props_off(false);
    r.run(200);
    assert!(!r.session.props_off_confirmed());
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 100, 500),
        Err(Refusal::PropsNotConfirmed)
    );
}

#[test]
fn stop_is_never_gated() {
    let mut r = Rig::new();
    r.session.stop(0); // no link, no confirmation, nothing: it still goes out
    assert_eq!(r.session.take_outbox().len(), 3);
}

#[test]
fn the_session_cannot_arm_or_send_setpoints() {
    // the bench app has no such command: every frame it produces in a busy session is checked
    let mut r = Rig::new();
    let mut types = std::collections::BTreeSet::new();
    for k in 0..200u64 {
        r.now_ms += 20;
        r.session.tick(r.now_ms);
        if k == 20 {
            r.session.set_props_off(true);
            r.session.calibrate(1);
            r.session.refresh_params();
            r.session.set_param(ParamId::RateKp, 30.0);
        }
        if k == 150 {
            let _ = r.session.motor_test(r.now_ms, 1, 100, 300);
            r.session.stop(r.now_ms);
        }
        for frame in r.session.take_outbox() {
            types.insert(frame[1]);
            r.drone.send(&frame);
        }
        r.drone.advance(20);
        for event in r.drone.poll_wire() {
            r.session.on_event(r.now_ms, event);
        }
    }
    assert!(!types.contains(&0x01) && !types.contains(&0x02), "{types:?}");
    assert!(types.contains(&0x03) && types.contains(&0x04));
}

#[test]
fn the_calibrations_run_and_report() {
    let mut r = Rig::new();
    r.run(2500);
    r.set(|b| b.pitch_deg = -2.0); // the table is not level
    r.run(1000);
    r.session.calibrate(2);
    r.run(1500);
    assert!(
        r.session
            .acks
            .iter()
            .filter(|a| **a == ("level calibration", AckCode::Ok))
            .count()
            >= 2,
        "{:?}",
        r.session.acks
    );
    assert_ne!(r.session.telemetry.unwrap().flags & FLAG_LEVEL_CALIBRATED, 0);
    r.session.refresh_params();
    r.run(200);
    let trim = r.session.params[ParamId::AccelTrimX as usize].unwrap().value;
    assert!((trim - 2.0_f32.to_radians().sin()).abs() < 0.005, "{trim}");
    assert!(r.session.telemetry.unwrap().rpy_cdeg[1].abs() < 30);
}

#[test]
fn the_wizard_passes_a_board_built_right() {
    let mut r = Rig::new();
    let mut w = Wizard::new();
    r.run(3000);
    w.record(wizard::judge(Step::Identify, &r.snapshot()));
    w.record(wizard::judge_battery(&r.snapshot(), 3890));
    w.record(wizard::judge(Step::Level, &r.snapshot()));
    r.set(|b| b.pitch_deg = 30.0);
    r.run(1500);
    w.record(wizard::judge(Step::NoseDown, &r.snapshot()));
    r.set(|b| (b.pitch_deg, b.roll_deg) = (0.0, 30.0));
    r.run(1500);
    w.record(wizard::judge(Step::LeftUp, &r.snapshot()));
    r.set(|b| (b.roll_deg, b.yaw_rate_dps) = (0.0, 90.0));
    r.run(1000);
    w.record(wizard::judge(Step::TurnCcw, &r.snapshot()));
    for (i, (pos, spin)) in wizard::EXPECTED.iter().enumerate() {
        w.record(wizard::judge_motor(i as u8, *pos, *spin));
    }
    assert!(w.finished() && w.all_passed(), "{:#?}", w.outcomes);
}

#[test]
fn the_wizard_catches_a_module_soldered_a_quarter_turn_round() {
    let mut r = Rig::new();
    r.set(|b| b.imu_turned = true);
    r.run(3000);
    assert_eq!(
        wizard::judge(Step::Level, &r.snapshot()).verdict,
        Verdict::Pass,
        "flat looks fine either way"
    );
    r.set(|b| b.pitch_deg = 30.0);
    r.run(1500);
    let o = wizard::judge(Step::NoseDown, &r.snapshot());
    assert_eq!(o.verdict, Verdict::Fail, "{o:?}");
    assert!(o.advice.contains("mount_rotation"));
}

#[test]
fn the_wizard_catches_a_dead_imu_a_missing_battery_and_wrong_motors() {
    let mut r = Rig::new();
    r.set(|b| b.battery = false);
    r.run(3000);
    let o = wizard::judge_battery(&r.snapshot(), 3900);
    assert_eq!(o.verdict, Verdict::Fail);
    assert!(o.measured.contains("no battery"));

    let mut s = r.snapshot();
    s.info = s.info.map(|mut i| {
        i.who_am_i = 0xFF;
        i
    });
    assert_eq!(wizard::judge(Step::Identify, &s).verdict, Verdict::Fail);

    assert_eq!(
        wizard::judge_motor(0, Position::None, Spin::Unknown).verdict,
        Verdict::Fail
    );
    assert_eq!(
        wizard::judge_motor(0, Position::FrontLeft, Spin::Cw).verdict,
        Verdict::Fail
    );
    assert_eq!(
        wizard::judge_motor(1, Position::RearRight, Spin::Ccw).verdict,
        Verdict::Fail
    );
    assert_eq!(
        wizard::judge_motor(1, Position::RearRight, Spin::Unknown).verdict,
        Verdict::Skipped
    );
    assert_eq!(
        wizard::judge_motor(3, Position::FrontLeft, Spin::Cw).verdict,
        Verdict::Pass
    );

    // a failure stays on its step; skipping moves on and is written down
    let mut w = Wizard::new();
    w.record(wizard::judge(Step::Identify, &s));
    assert_eq!(w.current(), Some(Step::Identify));
    w.next();
    w.next();
    assert_eq!(w.current(), Some(Step::Level));
    assert_eq!(w.outcome(Step::Battery).unwrap().verdict, Verdict::Skipped);
    assert!(!w.all_passed());
}

#[test]
fn the_battery_step_knows_where_the_converter_clips() {
    let s = Snapshot {
        vbat_mv: 4039,
        flags: mini_proto::FLAG_BATTERY_PRESENT,
        ..Snapshot::default()
    };
    let o = wizard::judge_battery(&s, 4180);
    assert_eq!(o.verdict, Verdict::Skipped);
    assert!(o.advice.contains("clips"));
    let s = Snapshot { vbat_mv: 3600, ..s };
    let o = wizard::judge_battery(&s, 3800);
    assert_eq!(o.verdict, Verdict::Fail);
    assert!(o.advice.contains("adc_gain_permille = 1056"), "{}", o.advice);
}
