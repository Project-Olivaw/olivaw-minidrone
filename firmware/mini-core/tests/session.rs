//! The safety contract, session half: the propellers-off confirmation belongs to the ground
//! station that gave it. The drone answers a confirmation with a token and a motor test has to
//! carry it, so a second ground station, or an app reopened inside the session timeout, cannot
//! spin a motor on somebody else's word. Also here: what the status frame reports.
//! Never weaken these tests.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::{Bench, TICK_MS, off, test};
use mini_core::{AckCode, Command, Outcome, State};
use mini_params as p;
use mini_proto::{NO_MOTOR, Reply, decode_reply, encode_command};

#[test]
fn a_motor_test_needs_the_token_of_the_confirmation() {
    let mut b = Bench::new();
    b.confirm_props_off();
    let token = b.token;

    // no token (the protocol 1 frame), a wrong one, a neighbour: all refused, nothing moves
    for wrong in [0, token.wrapping_add(1), token.wrapping_sub(1), !token] {
        if wrong == token {
            continue;
        }
        assert_eq!(b.send(test(wrong, 0, 100, 500)), AckCode::PropsNotConfirmed);
        assert!(off(&b.run(50)));
    }
    assert_eq!(b.send(test(token, 0, 100, 500)), AckCode::Ok);
    assert_eq!(*b.run(100).last().unwrap(), [100, 0, 0, 0]);
}

#[test]
fn a_protocol_1_motor_test_frame_is_refused_over_the_wire() {
    let mut b = Bench::new();
    b.confirm_props_off();
    // type 4 with the five byte payload of protocol 1: motor 0, duty 100, 500 ms, no token
    let mut frame = [0xD8, 0x04, 1, 0, 0, 100, 0, 0xF4, 0x01, 0, 0];
    let crc = mini_proto::crc16(&frame[..9]);
    frame[9..].copy_from_slice(&crc.to_le_bytes());
    let mut reply = [0u8; 16];
    let n = b.core.handle_frame(b.now_ms, &frame, &mut reply);
    match decode_reply(&reply[..n]).unwrap().1 {
        Reply::Ack(a) => assert_eq!(a.code, AckCode::PropsNotConfirmed),
        other => panic!("{other:?}"),
    }
    assert!(off(&b.run(100)));
}

#[test]
fn a_second_ground_station_cannot_use_the_first_ones_confirmation() {
    let mut b = Bench::new();
    b.confirm_props_off();
    let first = b.token;

    // the second station sees the flag in telemetry but was never given the token
    assert_eq!(b.send(test(0, 1, 100, 500)), AckCode::PropsNotConfirmed);

    // when it confirms for itself it gets its own token, and the first one stops working:
    // one person at a time vouches for the propellers
    b.confirm_props_off();
    let second = b.token;
    assert_ne!(first, second);
    assert_eq!(b.send(test(first, 1, 100, 500)), AckCode::PropsNotConfirmed);
    assert!(off(&b.run(50)));
    assert_eq!(b.send(test(second, 1, 100, 500)), AckCode::Ok);
}

#[test]
fn a_token_dies_with_its_confirmation() {
    // taken back
    let mut b = Bench::new();
    b.confirm_props_off();
    let token = b.token;
    assert_eq!(b.send(Command::PropsOff { confirmed: false }), AckCode::Ok);
    assert_eq!(b.send(test(token, 0, 100, 100)), AckCode::PropsNotConfirmed);

    // the session timed out
    let mut b = Bench::new();
    b.confirm_props_off();
    let token = b.token;
    b.run(p::SESSION_TIMEOUT_MS + 100);
    assert_eq!(b.send(test(token, 0, 100, 100)), AckCode::PropsNotConfirmed);

    // the drone was armed in between
    let mut b = Bench::ready();
    b.confirm_props_off();
    let token = b.token;
    assert_eq!(b.send(Command::Arm), AckCode::Ok);
    assert_eq!(b.send(Command::Stop), AckCode::Ok);
    b.run(20);
    assert_eq!(b.send(test(token, 0, 100, 100)), AckCode::PropsNotConfirmed);

    // and a token is never reused by the next confirmation
    let mut b = Bench::new();
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..200 {
        b.confirm_props_off();
        assert!(seen.insert(b.token), "token {} came twice", b.token);
        b.run(TICK_MS);
    }
}

#[test]
fn the_token_goes_only_to_the_frame_that_confirmed() {
    let mut b = Bench::new();
    let mut frame = [0u8; 16];
    let n = encode_command(41, &Command::PropsOff { confirmed: true }, &mut frame);
    let mut reply = [0u8; 16];
    let len = b.core.handle_frame(b.now_ms, &frame[..n], &mut reply);
    let token = match decode_reply(&reply[..len]).unwrap().1 {
        Reply::Token(t) => {
            assert_eq!(t.command_seq, 41);
            t.token
        }
        other => panic!("{other:?}"),
    };
    assert_ne!(token, 0);
    // neither telemetry nor the status frame carries it: both go to every listener
    let t = b.core.telemetry();
    let s = b.core.status();
    let mut bytes = [0u8; 2 * mini_proto::MAX_FRAME];
    let a = mini_proto::encode_reply(1, &Reply::Telemetry(t), &mut bytes);
    let c = mini_proto::encode_reply(2, &Reply::Status(s), &mut bytes[a..]);
    let needle = token.to_le_bytes();
    assert!(
        !bytes[4..a - 2].windows(2).any(|w| w == needle)
            && !bytes[a + 4..a + c - 2].windows(2).any(|w| w == needle),
        "the token leaked into a broadcast frame"
    );
    // a refused confirmation gets an acknowledgement, not a token
    let mut armed = Bench::armed(400);
    assert_eq!(
        armed.outcome(Command::PropsOff { confirmed: true }),
        Outcome::Ack(AckCode::Armed)
    );
}

#[test]
fn the_status_frame_says_which_motor_runs_and_for_how_long() {
    let mut b = Bench::ready();
    let idle = b.core.status();
    assert_eq!((idle.test_motor, idle.test_left_ms), (NO_MOTOR, 0));

    b.confirm_props_off();
    assert_eq!(b.test(2, 150, 1000), AckCode::Ok);
    b.run(300);
    let s = b.core.status();
    assert_eq!(b.core.state(), State::MotorTest);
    assert_eq!(s.test_motor, 2);
    assert!(
        (690..=700).contains(&s.test_left_ms),
        "{} ms left",
        s.test_left_ms
    );

    // a second test replaces the first
    assert_eq!(b.test(0, 100, 400), AckCode::Ok);
    b.run(100);
    let s = b.core.status();
    assert_eq!(s.test_motor, 0);
    assert!((290..=300).contains(&s.test_left_ms));

    b.run(400);
    let s = b.core.status();
    assert_eq!((s.test_motor, s.test_left_ms), (NO_MOTOR, 0), "over");

    // a stop clears it at once
    assert_eq!(b.test(1, 100, 1000), AckCode::Ok);
    b.run(100);
    b.send(Command::Stop);
    let s = b.core.status();
    assert_eq!((s.test_motor, s.test_left_ms), (NO_MOTOR, 0));
}

#[test]
fn two_status_frames_give_the_measured_loop_rate() {
    let mut b = Bench::ready();
    let a = b.core.status();
    b.run(1000);
    let c = b.core.status();
    let hz = (c.ticks - a.ticks) * 1000 / (c.ms - a.ms);
    assert_eq!(hz, p::LOOP_HZ);
    assert_eq!(c.ms, b.core.telemetry().ms, "the same clock as telemetry");
}
