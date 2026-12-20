//! The safety rules of the bench app, each one pinned: STOP repeats until the drone answers,
//! nothing spins without a tick made in this session, an armed drone is refused, a test is
//! limited in duty and in time, and the app stops a test the drone let run too long.
#![allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};

use mini_bench::session::{Link, OVERRUN_MARGIN_MS, Refusal, Session};
use mini_bench::stop::{STOP_BURST, STOP_RESEND_MS, StopStatus};
use mini_bench::transport::simulated::{Bench, SimulatedDrone};
use mini_bench::transport::{Event, Transport};
use mini_proto::{
    Ack, AckCode, Command, FLAG_IMU_OK, FLAG_PROPS_OFF, Reason, Reply, State, Telemetry, Token,
    decode_command,
};

/// The simulated drone on a wire that can be cut in the app-to-drone direction.
struct Rig {
    drone: SimulatedDrone,
    session: Session,
    now_ms: u64,
    /// True: frames from the app are lost.
    cut: bool,
    /// Every command the app put on the wire, decoded.
    wire: Vec<Command>,
}

impl Rig {
    fn new() -> Self {
        Self {
            drone: SimulatedDrone::new(Arc::new(Mutex::new(Bench::default()))),
            session: Session::new(),
            now_ms: 0,
            cut: false,
            wire: Vec::new(),
        }
    }

    fn run(&mut self, ms: u64) {
        for _ in 0..ms / 10 {
            self.now_ms += 10;
            self.session.tick(self.now_ms);
            for frame in self.session.take_outbox() {
                self.wire.push(decode_command(&frame).unwrap().2);
                if !self.cut {
                    self.drone.send(&frame);
                }
            }
            self.drone.advance(10);
            for event in self.drone.poll_wire() {
                self.session.on_event(self.now_ms, event);
            }
        }
    }

    fn stops_sent(&self) -> usize {
        self.wire.iter().filter(|c| matches!(c, Command::Stop)).count()
    }

    /// Link up, propellers ticked off, drone agreeing.
    fn ready() -> Self {
        let mut r = Self::new();
        r.run(2500);
        r.session.set_props_off(true);
        r.run(200);
        assert!(r.session.props_off_confirmed());
        r
    }
}

/// Tick the box in a session fed by hand: the drone's part (a token for that tick, then
/// telemetry with the flag) is played here.
fn confirm(s: &mut Session, now_ms: u64, state: State) {
    s.set_props_off(true);
    let seq = s
        .take_outbox()
        .iter()
        .filter_map(|f| decode_command(f).ok())
        .find(|(_, _, c)| matches!(c, Command::PropsOff { confirmed: true }))
        .map(|(seq, _, _)| seq)
        .unwrap();
    s.on_event(
        now_ms,
        Event::Reply(Reply::Token(Token {
            command_seq: seq,
            token: 0x5A17,
        })),
    );
    s.on_event(now_ms, telemetry(state, FLAG_PROPS_OFF, [0; 4]));
}

fn telemetry(state: State, flags: u8, duty: [u16; 4]) -> Event {
    Event::Reply(Reply::Telemetry(Telemetry {
        ms: 0,
        state,
        reason: Reason::Boot,
        flags: flags | FLAG_IMU_OK,
        rpy_cdeg: [0; 3],
        gyro_ddps: [0; 3],
        accel_mg: [0, 0, 1000],
        raw_gyro: [0; 3],
        raw_accel: [0; 3],
        duty_permille: duty,
        vbat_mv: 3900,
        throttle_cap_permille: 1000,
        loop_us: 140,
        period_us: 2000,
    }))
}

#[test]
fn stop_is_sent_again_and_again_until_the_drone_acknowledges() {
    let mut r = Rig::ready();
    assert_eq!(r.session.motor_test(r.now_ms, 1, 150, 3000), Ok(()));
    r.run(300);
    assert_eq!(r.drone.duty_permille(), [0, 150, 0, 0]);

    // the wire drops everything the app says: the stop cannot arrive
    r.cut = true;
    r.session.stop(r.now_ms);
    let pressed = r.now_ms;
    r.run(500);
    assert_eq!(r.session.stop_status(), StopStatus::Pending { since_ms: pressed });
    let expected = STOP_BURST + (500 / STOP_RESEND_MS) as usize;
    assert!(
        r.stops_sent() >= expected - 1 && r.stops_sent() <= expected + 1,
        "a burst, then one every {STOP_RESEND_MS} ms: {}",
        r.stops_sent()
    );
    assert_eq!(
        r.drone.duty_permille(),
        [0, 150, 0, 0],
        "it really did not arrive"
    );
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 100, 500),
        Err(Refusal::StopPending),
        "nothing else spins while a stop is unanswered"
    );

    // the wire comes back: the next repeat gets through and is answered
    r.cut = false;
    r.run(100);
    assert_eq!(r.drone.duty_permille(), [0; 4]);
    let StopStatus::Acknowledged { after_ms, .. } = r.session.stop_status() else {
        panic!("{:?}", r.session.stop_status())
    };
    assert!((500..=620).contains(&after_ms), "{after_ms}");
    let sent = r.stops_sent();
    r.run(1000);
    assert_eq!(r.stops_sent(), sent, "no more stops once acknowledged");
    assert_eq!(r.session.acks.back(), Some(&("stop", AckCode::Ok)));
    assert_eq!(r.session.telemetry.unwrap().state, State::Disarmed);
}

#[test]
fn stop_goes_out_with_no_link_and_keeps_going() {
    let mut s = Session::new();
    s.stop(0);
    assert_eq!(s.take_outbox().len(), STOP_BURST);
    for k in 1..=40 {
        s.tick(k * STOP_RESEND_MS);
    }
    let stops = s
        .take_outbox()
        .iter()
        .filter(|f| matches!(decode_command(f).unwrap().2, Command::Stop))
        .count();
    assert_eq!(stops, 40);
    assert_eq!(s.stop_status(), StopStatus::Pending { since_ms: 0 });
}

#[test]
fn a_confirmation_from_an_earlier_session_does_not_count() {
    let mut r = Rig::ready();
    // the app is closed and opened again within the drone's ten seconds: a new session
    r.session = Session::new();
    r.run(600);
    assert_eq!(r.session.link(r.now_ms), Link::Live);
    assert!(r.session.drone_holds_props_off(), "the drone still holds it");
    assert!(
        !r.session.props_off_confirmed(),
        "nobody ticked the box in this session"
    );
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 100, 500),
        Err(Refusal::PropsNotConfirmed)
    );
    assert!(
        !r.wire
            .iter()
            .rev()
            .take(20)
            .any(|c| matches!(c, Command::MotorTest { .. }))
    );
    r.session.set_props_off(true);
    r.run(100);
    assert_eq!(r.session.motor_test(r.now_ms, 0, 100, 500), Ok(()));
}

#[test]
fn when_the_drone_forgets_the_confirmation_the_box_clears() {
    let mut r = Rig::ready();
    // ten seconds of silence from the app: the drone drops the confirmation
    r.cut = true;
    r.run(u64::from(mini_params::SESSION_TIMEOUT_MS) + 500);
    r.cut = false;
    r.run(1000);
    assert_eq!(r.session.link(r.now_ms), Link::Live);
    assert!(!r.session.drone_holds_props_off());
    assert!(!r.session.props_off_confirmed());
    // and it does not come back by itself: the person has to look and tick again
    r.session
        .on_event(r.now_ms, telemetry(State::Disarmed, FLAG_PROPS_OFF, [0; 4]));
    assert!(!r.session.props_off_confirmed());
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 100, 500),
        Err(Refusal::PropsNotConfirmed)
    );
}

#[test]
fn an_armed_drone_is_refused_whatever_else_is_true() {
    // this app cannot arm, so the armed state is fed in as the telemetry another ground
    // station's arming would produce
    for state in [State::Armed, State::Failsafe] {
        let mut s = Session::new();
        confirm(&mut s, 100, state);
        assert!(s.props_off_confirmed());
        assert_eq!(s.motor_test(100, 0, 50, 200), Err(Refusal::NotDisarmed));
        assert_eq!(s.motor_test_blocked(100), Some(Refusal::NotDisarmed));
        assert!(s.take_outbox().is_empty(), "nothing went out");
    }
    // the same telemetry, disarmed: accepted
    let mut s = Session::new();
    confirm(&mut s, 100, State::Disarmed);
    assert_eq!(s.motor_test(100, 0, 50, 200), Ok(()));
}

#[test]
fn duty_and_time_are_capped_by_one_constant_each() {
    let mut r = Rig::ready();
    let cap = mini_params::MOTOR_TEST_MAX_PERMILLE;
    let longest = mini_params::MOTOR_TEST_MAX_MS as u16;
    assert_eq!(
        (r.session.duty_cap_permille(), r.session.duration_cap_ms()),
        (cap, longest)
    );
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, cap + 1, 500),
        Err(Refusal::OutOfRange)
    );
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 1000, 500),
        Err(Refusal::OutOfRange)
    );
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 100, 0),
        Err(Refusal::OutOfRange)
    );
    // a drone that reported a larger limit does not raise the app's own
    let mut info = r.session.info.unwrap();
    info.motor_test_max_permille = 1000;
    info.motor_test_max_ms = 60_000;
    r.session.info = Some(info);
    assert_eq!(
        (r.session.duty_cap_permille(), r.session.duration_cap_ms()),
        (cap, longest)
    );
    // a longer time than allowed is shortened on the wire, and the test ends by itself
    assert_eq!(r.session.motor_test(r.now_ms, 3, cap, u16::MAX), Ok(()));
    r.run(100);
    let Some(&Command::MotorTest {
        motor: 3,
        duty_permille,
        duration_ms,
        token,
    }) = r.wire.last()
    else {
        panic!("{:?}", r.wire.last())
    };
    assert_eq!((duty_permille, duration_ms), (cap, longest));
    assert_ne!(token, 0, "it carries the token the drone gave this session");
    assert_eq!(r.drone.duty_permille(), [0, 0, 0, cap]);
    assert!(
        r.session.spun[3],
        "the drone accepted it: the wizard may record an answer"
    );
    r.run(u64::from(longest) + 100);
    assert_eq!(r.drone.duty_permille(), [0; 4], "time is up");
    assert!(!r.session.overrun);
    assert_eq!(r.stops_sent(), 0, "and the app had no reason to step in");
}

#[test]
fn a_test_the_drone_lets_run_past_its_time_is_stopped_by_the_app() {
    // a drone with a broken timer, played by hand: it reports the test still running
    let mut s = Session::new();
    confirm(&mut s, 1000, State::Disarmed);
    assert_eq!(s.motor_test(1000, 2, 100, 500), Ok(()));
    s.take_outbox();
    let mut now = 1000;
    while now < 1500 + OVERRUN_MARGIN_MS - 20 {
        now += 20;
        s.on_event(now, telemetry(State::MotorTest, FLAG_PROPS_OFF, [0, 0, 100, 0]));
        s.tick(now);
    }
    assert!(!s.overrun, "inside the margin nothing happens");
    assert_eq!(s.stop_status(), StopStatus::Idle);
    for _ in 0..3 {
        now += 20;
        s.on_event(now, telemetry(State::MotorTest, FLAG_PROPS_OFF, [0, 0, 100, 0]));
        s.tick(now);
    }
    assert!(s.overrun);
    assert!(matches!(s.stop_status(), StopStatus::Pending { .. }));
    let stops = s
        .take_outbox()
        .iter()
        .filter(|f| matches!(decode_command(f).unwrap().2, Command::Stop))
        .count();
    assert!(stops >= STOP_BURST);
    assert!(
        s.take_journal().iter().any(|(kind, _)| *kind == "safety"),
        "and it is written down"
    );
}

#[test]
fn only_the_token_given_to_this_sessions_tick_opens_the_gate() {
    // the flag alone is not enough: it says SOME ground station confirmed
    let mut s = Session::new();
    s.set_props_off(true);
    s.on_event(100, telemetry(State::Disarmed, FLAG_PROPS_OFF, [0; 4]));
    assert!(!s.props_off_confirmed(), "ticked, flag set, but no token came");
    assert_eq!(s.motor_test(100, 0, 50, 200), Err(Refusal::PropsNotConfirmed));
    // a token that answers somebody else's command is not ours
    s.on_event(
        110,
        Event::Reply(Reply::Token(Token {
            command_seq: 0x7777,
            token: 9,
        })),
    );
    assert!(!s.props_off_confirmed());
    // a token with nobody having ticked is not taken either
    let mut idle = Session::new();
    idle.on_event(
        100,
        Event::Reply(Reply::Token(Token {
            command_seq: 1,
            token: 9,
        })),
    );
    idle.on_event(100, telemetry(State::Disarmed, FLAG_PROPS_OFF, [0; 4]));
    assert!(!idle.props_off_confirmed());

    // the real exchange, against the firmware's core
    let mut r = Rig::ready();
    assert_eq!(r.session.acks.back(), Some(&("propellers off", AckCode::Ok)));
    assert_eq!(r.session.motor_test(r.now_ms, 0, 100, 300), Ok(()));
    r.run(100);
    assert_eq!(r.drone.duty_permille(), [100, 0, 0, 0]);
    // unticking kills the token in the app and in the drone
    r.session.set_props_off(false);
    r.run(100);
    assert_eq!(r.drone.duty_permille(), [0; 4], "taking it back stops the test");
    assert_eq!(
        r.session.motor_test(r.now_ms, 0, 100, 300),
        Err(Refusal::PropsNotConfirmed)
    );
}

#[test]
fn a_token_the_drone_refuses_clears_the_box() {
    let mut s = Session::new();
    confirm(&mut s, 100, State::Disarmed);
    assert_eq!(s.motor_test(100, 1, 80, 300), Ok(()));
    let (seq, command_type, _) = decode_command(&s.take_outbox()[0]).unwrap();
    // another ground station confirmed in between: our token is dead and the drone says so
    s.on_event(
        120,
        Event::Reply(Reply::Ack(Ack {
            command_type,
            command_seq: seq,
            code: AckCode::PropsNotConfirmed,
        })),
    );
    assert!(!s.props_off_confirmed(), "look again, tick again");
    assert!(!s.spun[1]);
    assert_eq!(s.motor_test(130, 1, 80, 300), Err(Refusal::PropsNotConfirmed));
}

#[test]
fn the_status_frame_names_the_motor_under_test_and_gives_the_measured_loop_rate() {
    let mut r = Rig::ready();
    assert_eq!(r.session.status.test(), None);
    let hz = r
        .session
        .status
        .loop_hz()
        .expect("two status frames far enough apart");
    assert!((hz - 500.0).abs() < 5.0, "{hz}");
    assert_eq!(r.session.motor_test(r.now_ms, 3, 120, 1000), Ok(()));
    r.run(300);
    let (motor, left_ms) = r.session.status.test().expect("a test is running");
    assert_eq!(motor, 3);
    assert!((600..=800).contains(&left_ms), "{left_ms}");
    r.run(900);
    assert_eq!(r.session.status.test(), None);
}
