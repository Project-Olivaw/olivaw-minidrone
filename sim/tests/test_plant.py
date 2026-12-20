"""The physics on its own, against numbers worked by hand (derivations/01)."""

import math

import numpy as np
import pytest

from mini_sim.params import G, load
from mini_sim.plant import FreeBody, Perturbation, RigBody, euler, rotation

P = load()
DT = 1 / P["control"]["loop_hz"]


def fly(body, duty, seconds):
    for _ in range(round(seconds / DT)):
        body.step(np.asarray(duty, dtype=float))


def airborne(z=1.0):
    b = FreeBody(P)
    b.pos[2] = z
    return b


def test_free_fall():
    b = airborne(10.0)
    b.k_lin = 0.0
    fly(b, [0, 0, 0, 0], 1.0)
    assert b.vel[2] == pytest.approx(-G, rel=1e-3)
    assert b.pos[2] == pytest.approx(10.0 - G / 2, abs=0.01)


def test_hover_duty_holds_height():
    hover = P.duty_from_thrust(P.mass_kg * G / 4)
    assert hover == pytest.approx(0.721, abs=0.002)                 # derivations/01
    b = airborne()
    b.thrust[:] = P.mass_kg * G / 4
    fly(b, [hover] * 4, 2.0)
    assert abs(b.pos[2] - 1.0) < 1e-3 and np.allclose(b.omega, 0.0)


def test_motor_lag_is_first_order():
    b = airborne()
    fly(b, [1, 1, 1, 1], P["motors"]["time_constant_s"])
    assert b.thrust[0] / P.max_thrust_n == pytest.approx(1 - math.exp(-1), abs=0.02)


@pytest.mark.parametrize("more, axis, sign", [((2, 3), 0, +1), ((1, 2), 1, +1), ((1, 3), 2, +1), ((0, 2), 2, -1)])
def test_torque_signs(more, axis, sign):
    """Left motors (M3, M4) up: roll left-side-up. Back motors (M2, M3) up: nose down.
    Clockwise propellers (M2, M4) up: the body turns counter-clockwise."""
    b = airborne()
    duty = np.full(4, 0.6)
    duty[list(more)] = 0.7
    fly(b, duty, 0.05)
    assert sign * b.omega[axis] > 0.03                             # yaw is the weak axis
    others = [i for i in range(3) if i != axis]
    assert np.all(np.abs(b.omega[others]) < 1e-6)


def test_roll_acceleration_by_hand():
    # 0.01 N more on each left motor and 0.01 N less on each right: 4 * 0.01 N * 42.2 mm = 1.69 mN m
    b = airborne()
    b.motor_tau = 1e-6 * 1e3                                       # nearly instant motors
    f = np.array([0.13, 0.13, 0.15, 0.15])
    fly(b, [P.duty_from_thrust(v) for v in f], 0.02)
    expected = 1.69e-3 / P.inertia_kg_m2[0] * 0.02
    assert b.omega[0] == pytest.approx(expected, rel=0.08)


def test_quaternion_stays_unit_and_euler_matches():
    b = airborne()
    b.omega[:] = (1.0, -0.5, 0.3)
    fly(b, [0.69] * 4, 0.3)
    assert np.linalg.norm(b.q) == pytest.approx(1.0, abs=1e-12)
    r = rotation(b.q)
    assert np.allclose(r @ r.T, np.eye(3), atol=1e-9)
    roll, pitch, _ = euler(b.q)
    assert r[2, 2] == pytest.approx(math.cos(roll) * math.cos(pitch), abs=1e-9)


def test_imu_at_rest_and_tilted():
    b = FreeBody(P)
    fly(b, [0] * 4, 0.1)
    accel, gyro = b.imu_counts()
    assert accel == [0, 0, 4096] and gyro == [0, 0, 0]
    rig = RigBody(P, roll0_rad=math.radians(30))
    rig.friction = 1.0                                              # held still
    fly(rig, [0] * 4, 0.1)
    accel, _ = rig.imu_counts()
    # left side up: "up" leans towards body +y, and body y is minus the chip's x (the module is a quarter turn round)
    assert accel[0] == pytest.approx(-4096 * 0.5, abs=2) and accel[1] == 0
    assert accel[2] == pytest.approx(4096 * math.cos(math.radians(30)), abs=2)


def test_the_floor_holds_it():
    b = FreeBody(P)
    fly(b, [0.3] * 4, 0.5)                                          # not enough to lift
    assert b.pos[2] == 0.0 and b.on_ground
    fly(b, [1.0] * 4, 0.5)
    assert b.pos[2] > 0.2 and not b.on_ground


def test_rig_swings_like_a_pendulum_and_stops_at_the_pegs():
    rig = RigBody(P, roll0_rad=math.radians(10))
    rig.friction = 0.0
    period = 2 * math.pi * math.sqrt(rig.ixx / rig.pendulum)       # small-angle pendulum, a few seconds
    fly(rig, [0] * 4, period)
    assert math.degrees(rig.s.roll) == pytest.approx(10.0, abs=0.3)
    pushed = RigBody(P, Perturbation())
    pushed.external_torque = np.array([5e-3, 0.0, 0.0])
    fly(pushed, [0] * 4, 1.0)
    assert math.degrees(pushed.s.roll) == pytest.approx(P["rig"]["stop_angle_deg"]) and pushed.s.hits > 0
