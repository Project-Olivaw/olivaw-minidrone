//! Every command and reply survives encode then decode, and damage is caught.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used)]

use mini_proto::{
    Ack, AckCode, Command, DecodeError, Info, MAX_FRAME, NO_MOTOR, Param, ParamId, Reason, Reply, State,
    Status, Telemetry, Token, decode_command, decode_reply, encode_command, encode_reply,
};

fn commands() -> Vec<Command> {
    vec![
        Command::Setpoint {
            throttle_permille: 512,
            roll_cdeg: -1234,
            pitch_cdeg: 2500,
            yaw_rate_ddps: -900,
        },
        Command::Arm,
        Command::Stop,
        Command::MotorTest {
            motor: 3,
            duty_permille: 150,
            duration_ms: 1000,
            token: 0xBEEF,
        },
        Command::ThrottleCap { permille: 300 },
        Command::Ping,
        Command::PropsOff { confirmed: true },
        Command::PropsOff { confirmed: false },
        Command::Calibrate { what: 2 },
        Command::GetInfo,
        Command::SetParam {
            id: ParamId::RateKd,
            value: 1.25,
        },
        Command::GetParam { id: ParamId::YawKi },
    ]
}

fn telemetry() -> Telemetry {
    Telemetry {
        ms: 123_456_789,
        state: State::MotorTest,
        reason: Reason::LinkLoss,
        flags: 0xB6,
        rpy_cdeg: [-150, 275, 17_999],
        gyro_ddps: [12, -34, 56],
        accel_mg: [-20, 15, 1003],
        raw_gyro: [164, -328, 0],
        raw_accel: [61, -82, 4108],
        duty_permille: [0, 150, 0, 1000],
        vbat_mv: 3912,
        throttle_cap_permille: 300,
        loop_us: 412,
        period_us: 2031,
    }
}

#[test]
fn commands_round_trip() {
    for (k, c) in commands().iter().enumerate() {
        let mut buf = [0u8; MAX_FRAME];
        let n = encode_command(k as u16 + 1000, c, &mut buf);
        assert!(n >= 6, "{c:?}");
        let (seq, _, back) = decode_command(&buf[..n]).unwrap();
        assert_eq!((seq, back), (k as u16 + 1000, *c));
        assert!(decode_reply(&buf[..n]).is_err(), "a command is not a reply");
    }
}

#[test]
fn replies_round_trip() {
    let replies = [
        Reply::Telemetry(telemetry()),
        Reply::Ack(Ack {
            command_type: 4,
            command_seq: 77,
            code: AckCode::PropsNotConfirmed,
        }),
        Reply::Info(Info {
            proto: 1,
            fw: [0, 1, 0],
            board: 0,
            who_am_i: 0x70,
            motor_test_max_permille: 300,
            motor_test_max_ms: 3000,
            loop_hz: 500,
        }),
        Reply::Param(Param {
            id: ParamId::AngleKp,
            value: 6.0,
            min: 1.5,
            max: 24.0,
        }),
        Reply::Token(Token {
            command_seq: 12,
            token: 0xBEEF,
        }),
        Reply::Status(Status {
            ms: 5000,
            ticks: 2500,
            test_motor: 3,
            test_left_ms: 750,
        }),
        Reply::Status(Status {
            ms: 5000,
            ticks: 2500,
            test_motor: NO_MOTOR,
            test_left_ms: 0,
        }),
    ];
    for r in replies {
        let mut buf = [0u8; MAX_FRAME];
        let n = encode_reply(9, &r, &mut buf);
        assert!(n >= 6);
        assert_eq!(decode_reply(&buf[..n]).unwrap(), (9, r));
        assert!(decode_command(&buf[..n]).is_err(), "a reply is not a command");
    }
    let mut buf = [0u8; MAX_FRAME];
    assert_eq!(encode_reply(1, &Reply::Telemetry(telemetry()), &mut buf), 59);
}

#[test]
fn a_motor_test_in_the_protocol_1_layout_decodes_without_a_token() {
    // magic, type 4, seq 9, motor 2, duty 150, 1000 ms, then the checksum: no token field
    let mut frame = [0xD8, 0x04, 9, 0, 2, 150, 0, 0xE8, 0x03, 0, 0];
    let crc = mini_proto::crc16(&frame[..9]);
    frame[9..].copy_from_slice(&crc.to_le_bytes());
    let (seq, _, command) = decode_command(&frame).unwrap();
    assert_eq!(seq, 9);
    assert_eq!(
        command,
        Command::MotorTest {
            motor: 2,
            duty_permille: 150,
            duration_ms: 1000,
            token: 0
        }
    );
    // 6 bytes of payload is neither layout
    let mut odd = [0xD8, 0x04, 9, 0, 2, 150, 0, 0xE8, 0x03, 1, 0, 0];
    let crc = mini_proto::crc16(&odd[..10]);
    odd[10..].copy_from_slice(&crc.to_le_bytes());
    assert_eq!(decode_command(&odd), Err(DecodeError::Length));
}

#[test]
fn damage_is_caught() {
    let mut buf = [0u8; MAX_FRAME];
    let n = encode_command(1, &Command::Arm, &mut buf);
    for i in 0..n {
        for bit in 0..8 {
            let mut bad = buf;
            bad[i] ^= 1 << bit;
            assert!(decode_command(&bad[..n]).is_err(), "bit {bit} of byte {i}");
        }
    }
    assert!(decode_command(&buf[..n - 1]).is_err());
    assert_eq!(decode_command(&buf[..5]), Err(DecodeError::Length));
    assert_eq!(decode_command(&[]), Err(DecodeError::Length));
    assert_eq!(encode_command(1, &Command::Arm, &mut buf[..7]), 0);
}

#[test]
fn an_arm_frame_needs_its_key() {
    // a well-formed arm frame with the wrong key and a correct checksum
    let mut f = [0xD8, 0x02, 0x01, 0x00, 0x00, 0x00, 0, 0];
    let crc = mini_proto::crc16(&f[..6]);
    f[6..].copy_from_slice(&crc.to_le_bytes());
    assert_eq!(decode_command(&f), Err(DecodeError::Key));
}
