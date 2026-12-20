//! The shared protocol fixtures through this app's own receive path: the bytes as they travel
//! over serial, cut by the splitter, must come out as the frames the fixture names.
#![allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

use mini_bench::transport::{Event, Splitter};
use mini_proto::Reply;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn replies_in_the_fixture_arrive_as_events_and_commands_are_not_mistaken_for_them() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/proto.json");
    let cases: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut wire = b"INFO - boot\n".to_vec();
    for case in &cases {
        wire.extend(unhex(case["serial_hex"].as_str().unwrap()));
    }
    let mut out = Vec::new();
    Splitter::new().feed(&wire, &mut out);
    let replies: Vec<&Reply> = out
        .iter()
        .filter_map(|e| match e {
            Event::Reply(r) => Some(r),
            _ => None,
        })
        .collect();
    let expected = cases.iter().filter(|c| c["kind"] == "reply").count();
    assert_eq!(replies.len(), expected);
    assert!(expected >= 5);
    let Reply::Telemetry(t) = replies[0] else {
        panic!("the first reply is the telemetry frame")
    };
    assert_eq!(
        (t.vbat_mv, t.rpy_cdeg, t.duty_permille),
        (3870, [1234, -567, 9000], [690, 700, 680, 710])
    );
    // protocol 2: the token that answers a confirmation, and the status frame
    assert!(replies.iter().any(|r| matches!(
        r,
        Reply::Token(t) if (t.command_seq, t.token) == (12, 23063)
    )));
    assert!(replies.iter().any(|r| matches!(
        r,
        Reply::Status(s) if (s.ms, s.ticks, s.test_motor, s.test_left_ms) == (123_456, 61_728, 2, 640)
    )));
    assert!(replies.iter().any(|r| matches!(
        r,
        Reply::Status(s) if s.test_motor == mini_proto::NO_MOTOR
    )));
    assert_eq!(
        out.iter().filter(|e| matches!(e, Event::Log(_))).count(),
        1,
        "only the log line is text"
    );
}
