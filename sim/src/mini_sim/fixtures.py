"""Golden files both sides test against: `fixtures/proto.json` (frames) and `fixtures/mixer.json`
(mixer cases, thrust curve points). Written here, asserted by pytest and by `cargo test`."""

from __future__ import annotations

import json

from mini_sim import FIXTURES
from mini_sim.mixer import allocation, mix
from mini_sim.params import load
from mini_sim.proto import fixture as proto_fixture

MIXER_CASES = [  # (name, total thrust as a share of 4 * max, roll, pitch, yaw torque in N m)
    ("hover", 0.56, 0.0, 0.0, 0.0),
    ("roll", 0.56, 2.0e-3, 0.0, 0.0),
    ("pitch", 0.56, 0.0, -2.0e-3, 0.0),
    ("yaw", 0.56, 0.0, 0.0, 5.0e-4),
    ("all three", 0.5, 1.5e-3, 1.0e-3, -4.0e-4),
    ("yaw saturates", 0.56, 2.0e-3, 0.0, 5.0e-3),
    ("roll at full throttle", 1.0, 4.0e-3, 0.0, 0.0),
    ("roll at zero throttle", 0.0, 4.0e-3, 0.0, 0.0),
    ("roll beyond the motors", 0.5, 4.0e-2, 1.0e-2, 0.0),
    ("everything too much", 0.9, 3.0e-2, -3.0e-2, 1.0e-2),
]


def mixer_fixture() -> dict:
    p = load()
    a = allocation(p)
    cases = []
    for name, share, tx, ty, tz in MIXER_CASES:
        thrust = share * 4 * a.max_thrust_n
        out, saturated = mix(a, thrust, (tx, ty, tz))
        cases.append({"name": name, "thrust_n": thrust, "torque_nm": [tx, ty, tz],
                      "motors_n": [round(float(v), 7) for v in out], "saturated": saturated})
    curve = [{"thrust_n": round(p.max_thrust_n * k / 10, 6), "duty": round(p.duty_from_thrust(p.max_thrust_n * k / 10), 6)}
             for k in range(11)]
    return {"cases": cases, "thrust_curve": curve}


def render() -> dict[str, str]:
    return {"proto.json": json.dumps(proto_fixture(), indent=1) + "\n",
            "mixer.json": json.dumps(mixer_fixture(), indent=1) + "\n"}


def main() -> None:
    FIXTURES.mkdir(exist_ok=True)
    for name, text in render().items():
        (FIXTURES / name).write_text(text)
        print(f"wrote {FIXTURES / name}")


if __name__ == "__main__":
    main()
