//! Byte-exact agreement with `fixtures/proto.json`, written by `sim/src/mini_sim/proto.py`. The
//! desktop app and the phone app assert against the same file.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used, clippy::expect_used)]

use mini_proto::{
    Ack, AckCode, Command, Info, MAX_FRAME, Param, ParamId, Reason, Reply, State, Status, Telemetry, Token,
    decode_command, decode_reply, encode_command, encode_reply, stream,
};
use serde_json::Value;

fn fixture() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/proto.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn int<T: TryFrom<i64>>(v: &Value) -> T
where
    T::Error: std::fmt::Debug,
{
    T::try_from(v.as_i64().unwrap()).unwrap()
}

fn arr<T: TryFrom<i64> + Copy + Default, const N: usize>(v: &Value) -> [T; N]
where
    T::Error: std::fmt::Debug,
{
    let mut out = [T::default(); N];
    for (o, x) in out.iter_mut().zip(v.as_array().unwrap()) {
        *o = int(x);
    }
    out
}

const STATES: [(&str, State); 5] = [
    ("calibrating", State::Calibrating),
    ("disarmed", State::Disarmed),
    ("armed", State::Armed),
    ("failsafe", State::Failsafe),
    ("motor_test", State::MotorTest),
];
const REASONS: [(&str, Reason); 6] = [
    ("boot", Reason::Boot),
    ("command", Reason::Command),
    ("link_loss", Reason::LinkLoss),
    ("tilt", Reason::Tilt),
    ("imu_fault", Reason::ImuFault),
    ("battery", Reason::Battery),
];
const ACKS: [&str; 12] = [
    "ok",
    "calibrating",
    "throttle_high",
    "not_level",
    "moving",
    "imu_fault",
    "battery_low",
    "no_setpoint",
    "busy",
    "bad_value",
    "props_not_confirmed",
    "armed",
];
const PARAMS: [&str; 9] = [
    "rate_kp",
    "rate_ki",
    "rate_kd",
    "angle_kp",
    "yaw_kp",
    "yaw_ki",
    "accel_trim_x",
    "accel_trim_y",
    "accel_trim_z",
];

fn named<T: Copy>(table: &[(&str, T)], v: &Value) -> T {
    table.iter().find(|(n, _)| *n == v.as_str().unwrap()).unwrap().1
}

fn param_id(v: &Value) -> ParamId {
    let i = PARAMS.iter().position(|n| *n == v.as_str().unwrap()).unwrap();
    ParamId::from_u8(i as u8).unwrap()
}

fn command(name: &str, f: &Value) -> Command {
    match name {
        "setpoint" => Command::Setpoint {
            throttle_permille: int(&f["throttle_permille"]),
            roll_cdeg: int(&f["roll_cdeg"]),
            pitch_cdeg: int(&f["pitch_cdeg"]),
            yaw_rate_ddps: int(&f["yaw_rate_ddps"]),
        },
        "arm" => Command::Arm,
        "stop" | "stop_seq_zero" => Command::Stop,
        "motor_test" | "motor_test_token" => Command::MotorTest {
            motor: int(&f["motor"]),
            duty_permille: int(&f["duty_permille"]),
            duration_ms: int(&f["duration_ms"]),
            token: int(&f["token"]),
        },
        "throttle_cap" => Command::ThrottleCap {
            permille: int(&f["permille"]),
        },
        "ping" => Command::Ping,
        "props_off" | "props_off_clear" => Command::PropsOff {
            confirmed: f["confirmed"].as_bool().unwrap(),
        },
        "calibrate_gyro" | "calibrate_level" => Command::Calibrate {
            what: int(&f["what"]),
        },
        "get_info" => Command::GetInfo,
        "set_param" => Command::SetParam {
            id: param_id(&f["id"]),
            value: f["value"].as_f64().unwrap() as f32,
        },
        "get_param" => Command::GetParam {
            id: param_id(&f["id"]),
        },
        other => panic!("fixture command {other} is not covered by this test"),
    }
}

fn reply(name: &str, f: &Value) -> Reply {
    match name {
        "telemetry" | "telemetry_idle" => Reply::Telemetry(Telemetry {
            ms: int(&f["ms"]),
            state: named(&STATES, &f["state"]),
            reason: named(&REASONS, &f["reason"]),
            flags: int(&f["flags"]),
            rpy_cdeg: arr(&f["rpy_cdeg"]),
            gyro_ddps: arr(&f["gyro_ddps"]),
            accel_mg: arr(&f["accel_mg"]),
            raw_gyro: arr(&f["raw_gyro"]),
            raw_accel: arr(&f["raw_accel"]),
            duty_permille: arr(&f["duty_permille"]),
            vbat_mv: int(&f["vbat_mv"]),
            throttle_cap_permille: int(&f["throttle_cap_permille"]),
            loop_us: int(&f["loop_us"]),
            period_us: int(&f["period_us"]),
        }),
        "ack" => {
            let code = ACKS
                .iter()
                .position(|n| *n == f["code"].as_str().unwrap())
                .unwrap();
            Reply::Ack(Ack {
                command_type: int(&f["command_type"]),
                command_seq: int(&f["command_seq"]),
                code: AckCode::from_u8(code as u8).unwrap(),
            })
        }
        "info" => Reply::Info(Info {
            proto: int(&f["proto"]),
            fw: arr(&f["fw"]),
            board: int(&f["board"]),
            who_am_i: int(&f["who_am_i"]),
            motor_test_max_permille: int(&f["motor_test_max_permille"]),
            motor_test_max_ms: int(&f["motor_test_max_ms"]),
            loop_hz: int(&f["loop_hz"]),
        }),
        "param" => Reply::Param(Param {
            id: param_id(&f["id"]),
            value: f["value"].as_f64().unwrap() as f32,
            min: f["min"].as_f64().unwrap() as f32,
            max: f["max"].as_f64().unwrap() as f32,
        }),
        "token" => Reply::Token(Token {
            command_seq: int(&f["command_seq"]),
            token: int(&f["token"]),
        }),
        "status" | "status_idle" => Reply::Status(Status {
            ms: int(&f["ms"]),
            ticks: int(&f["ticks"]),
            test_motor: int(&f["test_motor"]),
            test_left_ms: int(&f["test_left_ms"]),
        }),
        other => panic!("fixture reply {other} is not covered by this test"),
    }
}

#[test]
fn every_fixture_frame_encodes_and_decodes_to_the_same_bytes() {
    let cases = fixture();
    assert!(cases.len() >= 23);
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        let (bytes, f) = (unhex(case["hex"].as_str().unwrap()), &case["fields"]);
        let seq: u16 = int(&f["seq"]);
        let mut buf = [0u8; MAX_FRAME];
        let n = match case["kind"].as_str().unwrap() {
            // a layout of an older protocol version: still decoded, no longer produced
            "legacy_command" => {
                let (got_seq, _, got) = decode_command(&bytes).unwrap();
                assert_eq!((got_seq, got), (seq, command(name, f)), "{name}: decode");
                buf[..bytes.len()].copy_from_slice(&bytes);
                bytes.len()
            }
            "command" => {
                let c = command(name, f);
                let (got_seq, _, got) = decode_command(&bytes).unwrap();
                assert_eq!((got_seq, got), (seq, c), "{name}: decode");
                encode_command(seq, &c, &mut buf)
            }
            _ => {
                let r = reply(name, f);
                assert_eq!(decode_reply(&bytes).unwrap(), (seq, r), "{name}: decode");
                encode_reply(seq, &r, &mut buf)
            }
        };
        assert_eq!(&buf[..n], &bytes[..], "{name}: encode");

        // the same frame as it travels over USB serial
        let wire = unhex(case["serial_hex"].as_str().unwrap());
        let mut enc = [0u8; 2 * MAX_FRAME];
        let m = stream::encode(&bytes, &mut enc);
        assert_eq!(&enc[..m], &wire[..], "{name}: serial encode");
        let mut d = stream::StreamDecoder::new();
        let frames: Vec<Vec<u8>> = wire
            .iter()
            .filter_map(|&b| match d.push(b) {
                Some(stream::Piece::Frame(fr)) => Some(fr.to_vec()),
                _ => None,
            })
            .collect();
        assert_eq!(frames, vec![bytes.clone()], "{name}: serial decode");
    }
}

#[test]
fn the_fixture_covers_every_command_and_reply_type() {
    let types: std::collections::BTreeSet<u8> = fixture()
        .iter()
        .map(|c| unhex(c["hex"].as_str().unwrap())[1])
        .collect();
    let all: Vec<u8> = (0x01..=0x0B).chain(0x81..=0x86).collect();
    assert_eq!(types.into_iter().collect::<Vec<_>>(), all);
}
