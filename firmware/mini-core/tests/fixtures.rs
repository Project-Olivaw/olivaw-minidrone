//! The mixer and the thrust curve against `fixtures/mixer.json`, computed by the simulator's
//! reference implementation (`sim/src/mini_sim/mixer.py`) for this airframe.
#![allow(clippy::pedantic, missing_docs, clippy::unwrap_used, clippy::expect_used)]

use mini_core::config::{MIXER, THRUST};
use serde_json::Value;

fn fixture() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/mixer.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn f32s<const N: usize>(v: &Value) -> [f32; N] {
    let mut out = [0.0; N];
    for (o, x) in out.iter_mut().zip(v.as_array().unwrap()) {
        *o = x.as_f64().unwrap() as f32;
    }
    out
}

#[test]
fn the_mixer_matches_the_reference() {
    let fx = fixture();
    let cases = fx["cases"].as_array().unwrap();
    assert!(cases.len() >= 10);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let got = MIXER.mix(
            case["thrust_n"].as_f64().unwrap() as f32,
            f32s(&case["torque_nm"]),
        );
        let want: [f32; 4] = f32s(&case["motors_n"]);
        for (g, w) in got.thrust_n.iter().zip(want) {
            assert!((g - w).abs() < 2e-5, "{name}: {:?} vs {want:?}", got.thrust_n);
        }
        assert_eq!(got.saturated, case["saturated"].as_bool().unwrap(), "{name}");
    }
}

#[test]
fn the_thrust_curve_matches_the_reference() {
    for point in fixture()["thrust_curve"].as_array().unwrap() {
        let duty = THRUST.duty_permille(point["thrust_n"].as_f64().unwrap() as f32);
        let want = point["duty"].as_f64().unwrap() * 1000.0;
        assert!((f64::from(duty) - want).abs() <= 1.0, "{point}");
    }
}

#[test]
fn the_allocation_signs_are_this_boards_layout() {
    // M1 front right (ccw), M2 rear right (cw), M3 rear left (ccw), M4 front left (cw)
    let sign = |v: [f32; 4]| v.map(|x| x.signum() as i8);
    assert_eq!(
        sign(MIXER.roll_n_per_nm),
        [-1, -1, 1, 1],
        "roll torque: left pair up"
    );
    assert_eq!(
        sign(MIXER.pitch_n_per_nm),
        [-1, 1, 1, -1],
        "pitch torque (nose down): rear pair up"
    );
    assert_eq!(
        sign(MIXER.yaw_n_per_nm),
        [-1, 1, -1, 1],
        "yaw torque (ccw): the clockwise propellers up"
    );
}
