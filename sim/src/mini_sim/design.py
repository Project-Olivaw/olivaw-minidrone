"""Controller gains, computed from the model. docs/derivations/04-pid-design.md is this file by hand.

Each rate loop commands an angular acceleration. From that command to the measured rate the plant is

    G(s) = exp(-s * Td) / (s * (tau * s + 1))

tau: motor thrust time constant; Td: gyro filter plus one loop period. The PID's zero cancels the
motor lag (kd = kp * tau), which leaves an integrator and the delay: the crossover is then set by
kp alone. kp is solved so the loop gain is exactly 1 at the chosen crossover.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

import numpy as np

from mini_sim.params import G, Params

W = np.logspace(-1, 3.5, 6000)          # rad/s grid for the margins


@dataclass(frozen=True)
class Gains:
    rate_kp: float
    rate_ki: float
    rate_kd: float
    yaw_kp: float
    yaw_ki: float
    angle_kp: float
    d_cutoff_hz: float


@dataclass(frozen=True)
class Margins:
    crossover_rad_s: float
    phase_deg: float
    gain_db: float


def plant(w: np.ndarray, tau: float, delay: float, gain: float = 1.0) -> np.ndarray:
    s = 1j * w
    return gain * np.exp(-s * delay) / (s * (tau * s + 1))


def pid(w: np.ndarray, kp: float, ki: float, kd: float, fc_hz: float) -> np.ndarray:
    s = 1j * w
    return kp + ki / s + kd * s / (s / (2 * math.pi * fc_hz) + 1)


def margins(L: np.ndarray, w: np.ndarray = W) -> Margins:
    """Phase margin at the first unity crossing and gain margin at the first -180 degree crossing."""
    mag, phase = np.abs(L), np.unwrap(np.angle(L))
    i = int(np.argmax(mag < 1.0))
    wc = float(np.interp(1.0, [mag[i], mag[i - 1]], [w[i], w[i - 1]]))
    pm = 180.0 + math.degrees(float(np.interp(wc, w, phase)))
    below = np.nonzero(phase < -math.pi)[0]
    gm = float("inf") if len(below) == 0 else -20 * math.log10(float(mag[below[0]]))
    return Margins(wc, pm, gm)


def _solve_kp(loop_at_unit_kp: complex) -> float:
    return 1.0 / abs(loop_at_unit_kp)


def design(p: Params) -> Gains:
    c, tau = p["control"], p["motors"]["time_constant_s"]
    delay, fc = c["loop_delay_ms"] / 1000.0, c["derivative_filter_hz"]
    wc = np.array([c["rate_crossover_rad_s"]])
    ki_ratio = c["rate_crossover_rad_s"] / c["integral_ratio"]          # ki = kp * this
    unit = pid(wc, 1.0, ki_ratio, tau, fc) * plant(wc, tau, delay)
    kp = _solve_kp(complex(unit[0]))
    wy = np.array([c["yaw_crossover_rad_s"]])
    ky_ratio = c["yaw_crossover_rad_s"] / c["integral_ratio"]
    unit_y = pid(wy, 1.0, ky_ratio, 0.0, fc) * plant(wy, tau, delay)
    kyp = _solve_kp(complex(unit_y[0]))
    angle_kp = c["rate_crossover_rad_s"] / c["angle_bandwidth_ratio"]
    return Gains(kp, kp * ki_ratio, kp * tau, kyp, kyp * ky_ratio, angle_kp, fc)


def trim_limit(p: Params) -> float:
    """What the roll and pitch integrators may learn, rad/s^2: the angular acceleration of the worst steady torque
    they are there for, a centre of mass off to one side and the two motors of that side too strong."""
    c = p["control"]
    arm = p["frame"]["motor_square_mm"] / 2000.0
    lever = c["trim_com_mm"] / 1000.0 + c["trim_side_pct"] / 100.0 * arm / 2.0
    return p.mass_kg * G * lever / min(p.inertia_kg_m2[:2])


def rate_loop(g: Gains, tau: float, delay: float, gain: float = 1.0, w: np.ndarray = W) -> np.ndarray:
    return pid(w, g.rate_kp, g.rate_ki, g.rate_kd, g.d_cutoff_hz) * plant(w, tau, delay, gain)


def yaw_loop(g: Gains, tau: float, delay: float, gain: float = 1.0, w: np.ndarray = W) -> np.ndarray:
    return pid(w, g.yaw_kp, g.yaw_ki, 0.0, g.d_cutoff_hz) * plant(w, tau, delay, gain)


def angle_loop(g: Gains, tau: float, delay: float, gain: float = 1.0, w: np.ndarray = W) -> np.ndarray:
    """Outer loop: angle_kp / s around the closed rate loop (the D term acts on the measurement only)."""
    G = plant(w, tau, delay, gain)
    s = 1j * w
    forward = (g.rate_kp + g.rate_ki / s) * G
    closed = forward / (1 + pid(w, g.rate_kp, g.rate_ki, g.rate_kd, g.d_cutoff_hz) * G)
    return g.angle_kp / s * closed


def report(p: Params) -> dict[str, Margins]:
    """Margins at the nominal plant and at the corners of what is not measured yet."""
    g, c = design(p), p["control"]
    tau, delay = p["motors"]["time_constant_s"], c["loop_delay_ms"] / 1000.0
    out = {"rate nominal": margins(rate_loop(g, tau, delay)), "yaw nominal": margins(yaw_loop(g, tau, delay)),
           "angle nominal": margins(angle_loop(g, tau, delay))}
    for name, kt, kg in (("motor 50% slower", 1.5, 1.0), ("motor 50% faster", 0.5, 1.0),
                         ("thrust 30% high", 1.0, 1.3), ("thrust 30% low", 1.0, 0.7),
                         ("slower and 30% high", 1.5, 1.3)):
        out[f"rate, {name}"] = margins(rate_loop(g, tau * kt, delay, kg))
        out[f"angle, {name}"] = margins(angle_loop(g, tau * kt, delay, kg))
    return out
