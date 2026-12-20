"""The X-quad allocation and its saturation rules: the reference the firmware's mixer is tested against.

    torque_x (roll)  =  sum( y_i * f_i)
    torque_y (pitch) =  sum(-x_i * f_i)
    torque_z (yaw)   =  sum(-spin_i * c * f_i)        c = torque_to_thrust_m

docs/derivations/02-mixer.md derives the inverse and the saturation order.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from mini_sim.params import Params


@dataclass(frozen=True)
class Allocation:
    roll: np.ndarray        # N of thrust per N m of roll torque, per motor
    pitch: np.ndarray
    yaw: np.ndarray
    max_thrust_n: float


def allocation(p: Params) -> Allocation:
    c = p["motors"]["torque_to_thrust_m"]
    roll = np.array([1.0 / (4 * m.y_m) for m in p.motors])
    pitch = np.array([-1.0 / (4 * m.x_m) for m in p.motors])
    yaw = np.array([-m.spin / (4 * c) for m in p.motors])
    return Allocation(roll, pitch, yaw, p.max_thrust_n)


def wrench(p: Params, thrust_n: np.ndarray) -> tuple[float, np.ndarray]:
    """Total thrust and body torque from four motor thrusts (the forward model the plant uses)."""
    c = p["motors"]["torque_to_thrust_m"]
    tx = sum(m.y_m * f for m, f in zip(p.motors, thrust_n, strict=True))
    ty = sum(-m.x_m * f for m, f in zip(p.motors, thrust_n, strict=True))
    tz = sum(-m.spin * c * f for m, f in zip(p.motors, thrust_n, strict=True))
    return float(np.sum(thrust_n)), np.array([tx, ty, tz])


def mix(a: Allocation, thrust_n: float, torque_nm: tuple[float, float, float]) -> tuple[np.ndarray, bool]:
    """Roll and pitch first, then the collective, then yaw. Mirrors firmware/drone-control/src/mixer.rs."""
    f_max, saturated = a.max_thrust_n, False
    rp = a.roll * torque_nm[0] + a.pitch * torque_nm[1]
    if np.ptp(rp) > f_max:
        rp = rp * (f_max / np.ptp(rp))
        saturated = True
    yaw = a.yaw * torque_nm[2]
    room = f_max - np.ptp(rp)
    if np.ptp(yaw) > room:
        yaw = yaw * (max(room / np.ptp(yaw), 0.0) if np.ptp(yaw) > 0 else 0.0)
        saturated = True
    delta = rp + yaw
    base = min(max(thrust_n, 0.0), 4 * f_max) / 4
    if base + delta.max() > f_max:
        base, saturated = f_max - delta.max(), True
    elif base + delta.min() < 0:
        base, saturated = -delta.min(), True
    return np.clip(base + delta, 0.0, f_max), saturated
