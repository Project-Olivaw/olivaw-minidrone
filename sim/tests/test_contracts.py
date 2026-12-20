"""What the simulator and the firmware must agree on."""

import json

import pytest

from mini_sim import FIXTURES, codegen, fixtures, proto
from mini_sim.params import load


def test_generated_constants_are_current():
    assert codegen.OUT.read_text() == codegen.render(load()), "run `uv run mini codegen`"
    assert codegen.OUT_TS.read_text() == codegen.render_ts(load()), "run `uv run mini codegen`"


def test_fixtures_are_current():
    for name, text in fixtures.render().items():
        assert (FIXTURES / name).read_text() == text, f"run `uv run mini fixtures` ({name})"


def test_crc_check_value():
    assert proto.crc16(b"123456789") == 0x29B1


def test_frames_round_trip():
    entries = {e["name"]: e for e in json.loads((FIXTURES / "proto.json").read_text())}
    seq, tel = proto.decode_reply(bytes.fromhex(entries["telemetry"]["hex"]))
    assert seq == 500 and isinstance(tel, proto.Telemetry)
    assert (tel.state, tel.vbat_mv, tel.rpy_cdeg, tel.raw_accel) == ("armed", 3870, (1234, -567, 9000), (-401, 868, 3981))
    seq, ack = proto.decode_reply(bytes.fromhex(entries["ack"]["hex"]))
    assert (seq, ack) == (3, proto.Ack(proto.T_MOTOR_TEST, 7, "props_not_confirmed"))
    assert proto.decode_reply(bytes.fromhex(entries["info"]["hex"]))[1].who_am_i == 0x70
    assert proto.decode_reply(bytes.fromhex(entries["param"]["hex"]))[1] == proto.Param("rate_kp", 30.5, 7.5, 120.0)
    assert len(bytes.fromhex(entries["telemetry"]["hex"])) == 59 <= 64


def test_serial_framing_has_no_zero_inside_and_survives_a_round_trip():
    # docs/protocol.md, "Serial": the worked examples
    assert proto.cobs_encode(bytes([0x11, 0x00, 0x22])) == bytes([0x02, 0x11, 0x02, 0x22])
    assert proto.cobs_encode(b"\x00") == b"\x01\x01" and proto.cobs_encode(b"") == b"\x01"
    for e in json.loads((FIXTURES / "proto.json").read_text()):
        wire = bytes.fromhex(e["serial_hex"])
        assert wire[0] == 0 and wire[-1] == 0 and 0 not in wire[1:-1], e["name"]
        assert len(wire) == len(bytes.fromhex(e["hex"])) + 3            # one code byte and the two zeros
    long = bytes(range(1, 255)) * 2
    assert proto.cobs_encode(long)[0] == 0xFF and 0 not in proto.cobs_encode(long)


def test_damaged_frames_are_rejected():
    good = proto.ack(1, proto.Ack(proto.T_PING, 1, "ok"))
    with pytest.raises(ValueError):
        proto.decode_reply(good[:-1] + bytes([good[-1] ^ 1]))
    with pytest.raises(ValueError):
        proto.decode_reply(b"\x00" + good[1:])
    with pytest.raises(ValueError):
        proto.decode_reply(proto.ping(1))          # a command is not a reply


def test_safety_numbers_are_sane():
    s, c = load()["safety"], load()["control"]
    assert s["link_timeout_ms"] >= 5 * 1000 / c["telemetry_hz"], "the timeout must survive a few lost setpoints"
    assert s["tilt_limit_deg"] > c["max_angle_deg"] + 20
    assert s["rig_throttle_cap_permille"] < 1000 * load().hover_fraction, "on the rig the drone must not be able to lift itself"
    assert load()["rig"]["stop_angle_deg"] < s["tilt_limit_deg"]


def test_bench_limits_are_sane():
    s, p = load()["safety"], load()
    assert s["motor_test_max_permille"] <= 300, "a bench test never needs more than a gentle spin"
    assert s["motor_test_max_ms"] <= 5000
    assert s["session_timeout_ms"] > s["motor_test_max_ms"], "a test must not outlive its session by design"
    assert p["battery"]["present_v"] < p["battery"]["critical_v"] < p["battery"]["low_v"] < p["battery"]["nominal_v"]
    link = p["link"]
    assert len(link["ap_password"]) >= 8 and link["udp_port"] not in (14550, 8080), "not the stock firmware's ports"
