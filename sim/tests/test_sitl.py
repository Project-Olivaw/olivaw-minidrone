"""The firmware's own core (`mini-sitl`) flying the model. Numbers here are simulation results
on unmeasured parameters: they show the design closes, not how the real drone will fly."""

import pytest

from mini_sim import scenarios, sitl
from mini_sim.params import load
from mini_sim.plant import FreeBody, Perturbation
from mini_sim.scenarios import Pilot

P = load()


@pytest.fixture(scope="session", autouse=True)
def binary():
    sitl.build()


def test_boots_disarmed_and_refuses_to_arm_too_early():
    with sitl.Sitl(FreeBody(P)) as s:
        pilot = Pilot(P)
        pilot.throttle = 0.0
        s.run(0.2, pilot)
        assert s.arm() == "calibrating"
        s.run(2.0, pilot)
        pilot.throttle = 600.0
        s.run(0.1, pilot)
        assert s.arm() == "throttle_high"
        assert all(d == (0, 0, 0, 0) for d in s.log.duty)
        assert s.log.state[0] == "calibrating" and s.log.state[-1] == "disarmed"


def test_hover():
    n = scenarios.hover().numbers
    assert n["state"] == "armed"
    assert n["tilt_max_deg"] < 2.0 and n["estimate_error_max_deg"] < 2.0
    assert n["height_error_max_m"] < 0.05
    assert n["saturated_ticks"] == 0 and 600 < n["duty_mean_permille"] < 780
    assert n["yaw_drift_deg"] < 5.0


@pytest.mark.parametrize("axis", ["roll", "pitch"])
def test_attitude_step(axis):
    n = scenarios.attitude_step(axis=axis).numbers
    assert n["rise_s"] < 0.25 and n["overshoot_pct"] < 25 and n["settle_s"] < 0.5
    assert n["cross_axis_max_deg"] < 1.0 and n["duty_max_permille"] < 1000
    # the known limit of an accelerometer-referenced estimate: it creeps while the drone accelerates
    assert abs(n["estimate_drift_after_1s5_deg"]) < 6.0


@pytest.mark.parametrize("pert", [
    Perturbation(inertia_scale=1.3), Perturbation(inertia_scale=0.7), Perturbation(thrust_scale=1.2),
    Perturbation(thrust_scale=0.85), Perturbation(motor_tau_scale=1.5), Perturbation(motor_tau_scale=0.5),
    Perturbation(cg_offset_m=(0.003, -0.003)), scenarios.REAL,
], ids=["heavy inertia", "light inertia", "strong motors", "weak motors", "slow motors", "fast motors", "cg 3 mm off",
        "noise, bias, mismatch"])
def test_step_survives_a_wrong_model(pert):
    n = scenarios.attitude_step(pert=pert).numbers
    assert n["state"] == "armed"
    assert n["rise_s"] < 0.35 and n["overshoot_pct"] < 40 and n["settle_s"] < 0.6


def test_saturation():
    n = scenarios.saturation().numbers
    assert n["saturated_ticks"] > 50, "the scenario must really saturate"
    assert n["duty_max_permille"] <= 1000 and n["duty_min_permille"] >= 0
    assert n["roll_reached_deg"] > 15.0, "roll is kept when the motors run out"
    assert n["roll_overshoot_back_deg"] < 5.0, "no wound-up integrator on the way back"
    assert n["tilt_end_deg"] < 3.0 and n["state"] == "armed"


@pytest.mark.parametrize("height_m", [0.5, 1.0, 2.0])
def test_link_loss(height_m):
    n = scenarios.link_loss(height_m=height_m).numbers
    s = P["safety"]
    assert 0.9 * s["link_timeout_ms"] / 1000 - 0.02 <= n["failsafe_after_s"] <= s["link_timeout_ms"] / 1000 + 0.01
    assert n["motors_off_after_s"] <= scenarios.failsafe_s(P) + 0.01
    assert (n["state"], n["reason"]) == ("disarmed", "link_loss")
    assert n["tilt_in_ramp_max_deg"] < 10.0, "it levels before it comes down"
    assert n["touchdown_speed_m_s"] < 2.0, "a fall from 2 m would be 6.3 m/s"
    assert n["height_gained_m"] < 0.1, "it never climbs away"


def test_tilt_cut():
    n = scenarios.tilt_cut().numbers
    assert (n["state"], n["reason"]) == ("disarmed", "tilt")
    assert n["cut_delay_ms"] <= 30.0


def test_stop_in_flight():
    with sitl.Sitl(FreeBody(P)) as s:
        pilot = Pilot(P)
        scenarios.start(s, pilot, P)
        s.stop()
        out = s.tick()
        assert out["duty"] == [0, 0, 0, 0] and s.log.state[-1] == "disarmed" and s.log.reason[-1] == "command"
        s.run(0.5, pilot)                                           # setpoints keep coming: nothing restarts
        assert all(d == (0, 0, 0, 0) for d in s.log.duty[-250:])


def test_imu_loss_in_flight():
    with sitl.Sitl(FreeBody(P)) as s:
        pilot = Pilot(P)
        scenarios.start(s, pilot, P)
        s.imu_alive = False
        s.run(0.05, pilot)
        assert s.log.duty[-1] == (0, 0, 0, 0) and s.log.reason[-1] == "imu_fault"


def test_rig():
    n = scenarios.rig_step().numbers
    assert n["state"] == "armed" and n["stop_hits"] == 0
    assert n["rise_s"] < 0.3 and n["overshoot_pct"] < 25 and n["settle_s"] < 0.8
    assert n["hold_error_max_deg"] < 1.5
    assert n["tap_peak_deg"] < 10.0 and n["tap_recover_s"] < 0.8
    assert n["duty_max_permille"] < 1000


def test_bench_motor_test_over_the_wire():
    """The bench path, with the bytes a ground station sends: no confirmation, no spin; and the
    confirmation is a token that the motor test has to carry (protocol 2)."""
    from mini_sim import proto

    with sitl.Sitl(FreeBody(P)) as s:
        s.run(0.1)
        assert s.send(proto.motor_test(s.next_seq(), 0, 150, 500, 0x1234)).code == "props_not_confirmed"
        s.run(0.1)
        assert all(d == (0, 0, 0, 0) for d in s.log.duty)
        seq = s.next_seq()
        assert s.send(proto.props_off(seq, True)) is None, "an accepted confirmation is answered with a token"
        assert isinstance(s.last_reply, proto.Token) and s.last_reply.command_seq == seq
        token = s.last_reply.token
        assert token != 0
        # the protocol 1 frame (no token) and a wrong token: refused
        assert s.send(proto.motor_test_v1(s.next_seq(), 3, 150, 500)).code == "props_not_confirmed"
        assert s.send(proto.motor_test(s.next_seq(), 3, 150, 500, token ^ 1)).code == "props_not_confirmed"
        assert s.send(proto.motor_test(s.next_seq(), 4, 150, 500, token)).code == "bad_value"
        too_much = P["safety"]["motor_test_max_permille"] + 1
        assert s.send(proto.motor_test(s.next_seq(), 0, too_much, 500, token)).code == "bad_value"
        assert s.send(proto.motor_test(s.next_seq(), 3, 150, 500, token)).code == "ok"
        s.run(0.4)
        assert s.log.duty[-1] == (0, 0, 0, 150) and s.log.state[-1] == "motor_test"
        s.run(0.2)
        assert s.log.duty[-1] == (0, 0, 0, 0)
        s.send(proto.motor_test(s.next_seq(), 1, 150, 2000, token))
        s.run(0.1)
        s.stop()
        assert s.tick()["duty"] == [0, 0, 0, 0]


def test_level_calibration_over_the_wire():
    from mini_sim import proto

    with sitl.Sitl(FreeBody(P)) as s:
        s.run(P["safety"]["gyro_calibration_ms"] / 1000 + 0.2)
        assert s.send(proto.calibrate(s.next_seq(), proto.CAL_LEVEL)).code == "ok"
        s.run(P["safety"]["accel_calibration_ms"] / 1000 + 0.1)
        assert s.log.acks[-1][1] == "ok", "the calibration reports when it ends"
        assert s.log.flags[-1] & proto.FLAG_LEVEL_CALIBRATED
        s.send(proto.get_param(s.next_seq(), "accel_trim_z"))
        assert isinstance(s.last_reply, proto.Param) and abs(s.last_reply.value) < 0.01
