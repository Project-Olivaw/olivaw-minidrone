"""Closed-loop flights against the firmware core. Each scenario returns its log and a dict of
numbers; `tests/test_sitl.py` asserts on them and `drone report` prints them.
"""

from __future__ import annotations

import math
from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from mini_sim import proto
from mini_sim.params import Params, load
from mini_sim.plant import NOMINAL, FreeBody, Perturbation, RigBody
from mini_sim.sitl import Log, Sitl

REAL = Perturbation(noise=True, gyro_bias_rad_s=(0.02, -0.015, 0.01), motor_mismatch=(1.03, 0.98, 1.0, 0.99))


@dataclass
class Result:
    name: str
    log: Log
    numbers: dict[str, float | str | bool]


class Pilot:
    """A ground station holding height by hand: a slow PD on the throttle around the hover value.
    The firmware has no altitude sensor; height is the pilot's job, as on the real kit."""

    def __init__(self, p: Params, height_m: float = 0.5) -> None:
        self.hover = 1000.0 * p.hover_fraction
        self.height = height_m
        self.roll_deg = self.pitch_deg = self.yaw_rate_dps = 0.0
        self.throttle: float | None = None       # a fixed throttle instead of the height hold
        self.silent = False                      # the link is dead

    def __call__(self, s: Sitl) -> None:
        if self.silent:
            return
        b = s.body
        if self.throttle is not None or not isinstance(b, FreeBody):
            throttle = self.throttle if self.throttle is not None else 0.0
        else:
            throttle = self.hover + 400.0 * (self.height - b.pos[2]) - 250.0 * b.vel[2]
        s.setpoint(throttle, self.roll_deg, self.pitch_deg, self.yaw_rate_dps)


def start(s: Sitl, pilot: Pilot, p: Params) -> None:
    """Sit still for the gyro calibration, arm, climb to the pilot's height."""
    throttle, pilot.throttle = pilot.throttle, 0.0
    s.run(p["safety"]["gyro_calibration_ms"] / 1000.0 + 0.3, pilot)
    code = s.arm()
    if code != "ok":
        raise RuntimeError(f"arming refused: {code}")
    pilot.throttle = throttle
    if isinstance(s.body, FreeBody):
        s.run(3.0, pilot)


def step_metrics(t: np.ndarray, y: np.ndarray, t0: float, target: float) -> dict[str, float]:
    """Rise time (10 to 90 %), overshoot and the time after which y stays within 15 % of the step."""
    i0 = int(np.searchsorted(t, t0))
    tt, yy = t[i0:] - t0, y[i0:] - y[i0 - 1]
    step = target - y[i0 - 1]
    frac = yy / step
    t10 = tt[np.argmax(frac >= 0.1)]
    t90 = tt[np.argmax(frac >= 0.9)] if np.any(frac >= 0.9) else math.inf
    outside = np.nonzero(np.abs(frac - 1.0) > 0.15)[0]
    settle = tt[min(outside[-1] + 1, len(tt) - 1)] if len(outside) else 0.0
    return {"rise_s": float(t90 - t10), "overshoot_pct": float(100.0 * (frac.max() - 1.0)), "settle_s": float(settle)}


def _free(p: Params, pert: Perturbation, flight: Callable[[Sitl, Pilot], dict], name: str, height_m: float = 0.5) -> Result:
    pilot = Pilot(p, height_m)
    with Sitl(FreeBody(p, pert)) as s:
        start(s, pilot, p)
        numbers = flight(s, pilot)
        return Result(name, s.log, numbers)


def hover(p: Params | None = None, pert: Perturbation = REAL, seconds: float = 6.0) -> Result:
    """Hold a hover with sensor noise, gyro bias and unequal motors."""
    p = p or load()

    def flight(s: Sitl, pilot: Pilot) -> dict:
        t0 = s.ms / 1000.0
        s.run(seconds, pilot)
        w = s.log.since(t0)
        rpy, pos, duty = s.log.array("rpy_deg")[w], s.log.array("pos")[w], s.log.array("duty")[w]
        est = s.log.array("est_rpy_deg")[w]
        return {"tilt_rms_deg": float(np.sqrt(np.mean(rpy[:, 0] ** 2 + rpy[:, 1] ** 2))),
                "tilt_max_deg": float(np.max(np.hypot(rpy[:, 0], rpy[:, 1]))),
                "estimate_error_max_deg": float(np.max(np.abs(est[:, :2] - rpy[:, :2]))),
                "height_error_max_m": float(np.max(np.abs(pos[:, 2] - pilot.height))),
                "yaw_drift_deg": float(abs(rpy[-1, 2] - rpy[0, 2])),
                "duty_mean_permille": float(duty.mean()), "duty_max_permille": float(duty.max()),
                "saturated_ticks": int(np.sum(np.array(s.log.flags[w]) & 1)), "state": s.log.state[-1]}

    return _free(p, pert, flight, "hover")


def attitude_step(p: Params | None = None, pert: Perturbation = NOMINAL, deg: float = 10.0, axis: str = "roll") -> Result:
    """A step in the roll (or pitch) setpoint from a hover, held for 0.6 s, then held on to
    show how far the estimate drifts while the drone accelerates sideways (derivations/03)."""
    p = p or load()

    def flight(s: Sitl, pilot: Pilot) -> dict:
        t0 = s.ms / 1000.0
        setattr(pilot, f"{axis}_deg", deg)
        s.run(0.6, pilot)
        col = 0 if axis == "roll" else 1
        m = step_metrics(np.array(s.log.t), s.log.array("rpy_deg")[:, col], t0, deg)
        # settling is judged on the estimate, the variable the loop controls; what the estimate
        # itself loses while the drone accelerates is reported apart, as the drift below
        m["settle_s"] = step_metrics(np.array(s.log.t), s.log.array("est_rpy_deg")[:, col], t0, deg)["settle_s"]
        w = s.log.since(t0)
        other = s.log.array("rpy_deg")[w][:, 1 - col]
        duty_max = float(s.log.array("duty")[w].max())
        s.run(0.9, pilot)
        drift = s.log.rpy_deg[-1][col] - s.log.est_rpy_deg[-1][col]
        return {**m, "cross_axis_max_deg": float(np.max(np.abs(other))), "duty_max_permille": duty_max,
                "estimate_drift_after_1s5_deg": float(drift), "state": s.log.state[-1]}

    return _free(p, pert, flight, f"{axis} step {deg:g} deg")


def saturation(p: Params | None = None) -> Result:
    """Full throttle with a roll step and a yaw demand: the mixer runs out of range and must
    keep roll, shed yaw, and leave no wound-up integrator behind."""
    p = p or load()

    def flight(s: Sitl, pilot: Pilot) -> dict:
        t0 = s.ms / 1000.0
        pilot.throttle, pilot.roll_deg, pilot.yaw_rate_dps = 1000.0, 20.0, 150.0
        s.run(0.8, pilot)
        w = s.log.since(t0)
        roll_during = s.log.array("rpy_deg")[w][:, 0]
        saturated = int(np.sum(np.array(s.log.flags[w]) & 1))
        t1 = s.ms / 1000.0
        pilot.throttle, pilot.roll_deg, pilot.yaw_rate_dps = None, 0.0, 0.0
        pilot.height = float(s.body.pos[2])
        s.run(1.5, pilot)
        after = s.log.array("rpy_deg")[s.log.since(t1)]
        duty = s.log.array("duty")[s.log.since(t0)]
        return {"saturated_ticks": saturated, "roll_reached_deg": float(roll_during[-1]),
                "roll_overshoot_back_deg": float(-after[:, 0].min()), "tilt_end_deg": float(np.hypot(*after[-1, :2])),
                "duty_max_permille": float(duty.max()), "duty_min_permille": float(duty.min()), "state": s.log.state[-1]}

    return _free(p, Perturbation(), flight, "saturation")


def failsafe_s(p: Params) -> float:
    """The longest a failsafe may take from the last setpoint to the motors off, when it did not begin in a climb."""
    s = p["safety"]
    return (s["link_timeout_ms"] + s["failsafe_descent_ms"] + s["failsafe_ramp_ms"]) / 1000.0


def link_loss(p: Params | None = None, height_m: float = 0.5) -> Result:
    """The ground station goes silent in a banked hover."""
    p = p or load()

    def flight(s: Sitl, pilot: Pilot) -> dict:
        pilot.roll_deg = 15.0
        s.run(1.0, pilot)
        t0 = s.ms / 1000.0
        pilot.silent = True
        s.run(failsafe_s(p) + 0.2, pilot)
        t, state = np.array(s.log.t), np.array(s.log.state)
        duty, rpy, pos = s.log.array("duty"), s.log.array("rpy_deg"), s.log.array("pos")
        w = s.log.since(t0)
        t_fail = t[w][np.argmax(state[w] == "failsafe")] - t0
        t_off = t[w][np.argmax(duty[w].sum(axis=1) == 0)] - t0
        ramp = (t >= t0 + t_fail + 0.3) & (t <= t0 + t_off) & (pos[:, 2] > 0.0)
        landed = np.argmax((pos[w][:, 2] <= 0.0) & (t[w] > t0 + 0.1))
        vz = np.gradient(pos[w][:, 2], t[w])
        side = np.hypot(*(pos[w][max(landed - 1, 0)][:2] - pos[w][0][:2]))
        return {"failsafe_after_s": float(t_fail), "motors_off_after_s": float(t_off),
                "tilt_in_ramp_max_deg": float(np.max(np.hypot(rpy[ramp, 0], rpy[ramp, 1]))) if ramp.any() else 0.0,
                "touchdown_speed_m_s": float(-vz[max(landed - 1, 0)]), "drift_m": float(side),
                "height_gained_m": float(pos[w][:, 2].max() - pos[w][0][2]), "state": s.log.state[-1], "reason": s.log.reason[-1]}

    return _free(p, Perturbation(), flight, "link loss", height_m)


def tilt_cut(p: Params | None = None) -> Result:
    """Something flips the drone (a prop strike, a hand): past the limit the motors must stop."""
    p = p or load()

    def flight(s: Sitl, pilot: Pilot) -> dict:
        t0 = s.ms / 1000.0
        s.body.external_torque = np.array([0.03, 0.0, 0.0])       # far beyond the motors' 0.02 N m
        limit = p["safety"]["tilt_limit_deg"]
        t_limit = t_off = math.nan
        for _ in range(500):
            pilot(s) if s.ms % 20 == 0 else None
            out = s.tick()
            now = s.ms / 1000.0 - t0
            if math.isnan(t_limit) and math.degrees(s.body.tilt_rad) > limit:
                t_limit = now
            if not math.isnan(t_limit) and sum(out["duty"]) == 0:
                t_off = now
                break
        return {"limit_crossed_s": t_limit, "cut_delay_ms": 1000.0 * (t_off - t_limit), "state": s.log.state[-1],
                "reason": s.log.reason[-1]}

    return _free(p, Perturbation(), flight, "tilt cut")


def rig_step(p: Params | None = None, pert: Perturbation = REAL, deg: float = 10.0) -> Result:
    """On the tether rig with the throttle capped: hold level, follow a roll step there and
    back, then take a tap from a finger."""
    p = p or load()
    body = RigBody(p, pert)
    pilot = Pilot(p)
    pilot.throttle = 0.0
    with Sitl(body) as s:
        start(s, pilot, p)
        s.send(proto.throttle_cap(s.next_seq(), p["safety"]["rig_throttle_cap_permille"]))
        pilot.throttle = 1000.0                                    # the cap, not the stick, sets the thrust
        t0 = s.ms / 1000.0
        s.run(1.5, pilot)
        hold = s.log.array("rpy_deg")[s.log.since(t0 + 1.0)][:, 0]
        t1 = s.ms / 1000.0
        pilot.roll_deg = deg
        s.run(1.0, pilot)
        m = step_metrics(np.array(s.log.t), s.log.array("rpy_deg")[:, 0], t1, deg)
        pilot.roll_deg = 0.0
        s.run(1.0, pilot)
        t2 = s.ms / 1000.0
        body.external_torque = np.array([2.0e-3, 0.0, 0.0])        # a finger: 2 mN m for 0.1 s
        s.run(0.1, pilot)
        body.external_torque = np.zeros(3)
        s.run(1.0, pilot)
        tap = s.log.array("rpy_deg")[s.log.since(t2)][:, 0]
        tt = np.array(s.log.t)[s.log.since(t2)] - t2
        outside = np.nonzero(np.abs(tap) > 1.0)[0]
        duty = s.log.array("duty")[s.log.since(t0)]
        numbers = {**m, "hold_error_max_deg": float(np.max(np.abs(hold))), "tap_peak_deg": float(np.max(np.abs(tap))),
                   "tap_recover_s": float(tt[outside[-1]]) if len(outside) else 0.0,
                   "duty_mean_permille": float(duty.mean()), "duty_max_permille": float(duty.max()),
                   "stop_hits": body.s.hits, "state": s.log.state[-1]}
        return Result("rig step", s.log, numbers)


ALL: dict[str, Callable[[], Result]] = {
    "hover": hover, "roll_step": attitude_step, "pitch_step": lambda: attitude_step(axis="pitch"),
    "saturation": saturation, "link_loss": link_loss, "tilt_cut": tilt_cut, "rig_step": rig_step,
}
