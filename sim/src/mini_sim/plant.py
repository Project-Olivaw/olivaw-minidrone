"""The drone as physics: a rigid body with four lagging motors, drag, a floor and an IMU.

Two bodies share one interface (`step(duty)`, `imu_counts()`):
`FreeBody` flies in six degrees of freedom; `RigBody` is the drone strapped to the tether rig,
free only in roll. docs/derivations/01-quadrotor-dynamics.md has the equations.
Frames: world z up; body x forward, y left, z up; quaternion (w, x, y, z) turns body into world.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field

import numpy as np

from mini_sim.params import G, Params

SUBSTEPS = 4                      # physics steps per control tick


@dataclass(frozen=True)
class Perturbation:
    """How the real drone differs from params.toml (for robustness tests)."""

    inertia_scale: float = 1.0
    thrust_scale: float = 1.0
    motor_tau_scale: float = 1.0
    motor_mismatch: tuple[float, float, float, float] = (1.0, 1.0, 1.0, 1.0)
    cg_offset_m: tuple[float, float] = (0.0, 0.0)
    gyro_bias_rad_s: tuple[float, float, float] = (0.0, 0.0, 0.0)
    noise: bool = False
    seed: int = 1


NOMINAL = Perturbation()


def quat_mul(a: np.ndarray, b: np.ndarray) -> np.ndarray:
    aw, ax, ay, az = a
    bw, bx, by, bz = b
    return np.array([aw * bw - ax * bx - ay * by - az * bz, aw * bx + ax * bw + ay * bz - az * by,
                     aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw])


def rotation(q: np.ndarray) -> np.ndarray:
    """Body to world."""
    w, x, y, z = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
                     [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
                     [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)]])


def euler(q: np.ndarray) -> tuple[float, float, float]:
    """Roll, pitch, yaw (ZYX), rad."""
    w, x, y, z = q
    return (math.atan2(2 * (w * x + y * z), 1 - 2 * (x * x + y * y)),
            math.asin(max(-1.0, min(1.0, 2 * (w * y - z * x)))),
            math.atan2(2 * (w * z + x * y), 1 - 2 * (y * y + z * z)))


class _Body:
    """What both bodies share: the motors, the IMU and the bookkeeping."""

    def __init__(self, p: Params, pert: Perturbation) -> None:
        self.p, self.pert = p, pert
        self.dt = 1.0 / p["control"]["loop_hz"]
        self.h = self.dt / SUBSTEPS
        self.motor_tau = p["motors"]["time_constant_s"] * pert.motor_tau_scale
        self.thrust = np.zeros(4)                                  # newton, per motor
        self.xy = np.array([[m.x_m, m.y_m] for m in p.motors]) - np.array(pert.cg_offset_m)
        self.spin = np.array([m.spin for m in p.motors], dtype=float)
        self.c = p["motors"]["torque_to_thrust_m"]
        self.rng = np.random.default_rng(pert.seed)
        self.imu_tau = p["imu"]["dlpf_delay_ms"] / 1000.0
        self.to_chip = np.array(p["imu"]["mount_rotation"], dtype=float).T   # the firmware applies the mount; undo it here
        self.gyro_f = np.zeros(3)                                  # after the chip's low-pass filter
        self.accel_f = np.array([0.0, 0.0, 1.0])
        self.external_torque = np.zeros(3)                         # a hand, a gust: set by scenarios
        self.t = 0.0

    def _target(self, duty: np.ndarray) -> np.ndarray:
        scale = self.pert.thrust_scale * np.array(self.pert.motor_mismatch)
        return np.array([self.p.thrust_from_duty(d) for d in duty]) * scale

    def _torque(self) -> np.ndarray:
        f = self.thrust
        return np.array([np.sum(self.xy[:, 1] * f), np.sum(-self.xy[:, 0] * f), np.sum(-self.spin * self.c * f)])

    def _sense(self, omega: np.ndarray, specific_g: np.ndarray) -> None:
        a = self.h / (self.h + self.imu_tau)
        self.gyro_f += a * (omega - self.gyro_f)
        self.accel_f += a * (specific_g - self.accel_f)

    def imu_counts(self) -> tuple[list[int], list[int]]:
        """Raw accelerometer and gyro counts in the chip's own axes, as the chip would send them."""
        imu = self.p["imu"]
        gyro = self.gyro_f + np.array(self.pert.gyro_bias_rad_s)
        accel = self.accel_f.copy()
        if self.pert.noise:
            gyro = gyro + self.rng.normal(0.0, math.radians(imu["gyro_noise_dps_rms"]), 3)
            accel = accel + self.rng.normal(0.0, imu["accel_noise_g_rms"], 3)
        a_lsb = 32768.0 / imu["accel_range_g"]
        g_lsb = 32768.0 / imu["gyro_range_dps"]
        clip = lambda v: int(max(-32768, min(32767, round(v))))  # noqa: E731
        accel, gyro = self.to_chip @ accel, self.to_chip @ gyro
        return [clip(v * a_lsb) for v in accel], [clip(math.degrees(v) * g_lsb) for v in gyro]


class FreeBody(_Body):
    """Free flight."""

    def __init__(self, p: Params, pert: Perturbation = NOMINAL) -> None:
        super().__init__(p, pert)
        self.mass = p.mass_kg
        self.inertia = np.array(p.inertia_kg_m2) * pert.inertia_scale
        self.pos, self.vel = np.zeros(3), np.zeros(3)
        self.q = np.array([1.0, 0.0, 0.0, 0.0])
        self.omega = np.zeros(3)
        self.k_lin = p["aero"]["linear_drag_n_per_m_s"]
        self.k_ang = p["aero"]["angular_drag_nm_per_rad_s"]
        self.on_ground = True

    def step(self, duty: np.ndarray) -> None:
        """One control period with this duty (0 to 1 per motor)."""
        target = self._target(np.asarray(duty, dtype=float))
        for _ in range(SUBSTEPS):
            self.thrust += (target - self.thrust) * (self.h / self.motor_tau)
            r = rotation(self.q)
            lift = r[:, 2] * np.sum(self.thrust)
            drag = -self.k_lin * self.vel
            accel = (lift + drag) / self.mass + np.array([0.0, 0.0, -G])
            torque = self._torque() - self.k_ang * self.omega + self.external_torque
            alpha = (torque - np.cross(self.omega, self.inertia * self.omega)) / self.inertia
            specific = r.T @ (lift + drag) / (self.mass * G)
            self.on_ground = self.pos[2] <= 0.0 and accel[2] <= 0.0 and self.vel[2] <= 0.0
            if self.on_ground:                                      # resting on its feet: the floor pushes back
                self.pos[2] = 0.0
                self.vel[:] = 0.0
                self.omega[:] = 0.0
                specific = r.T @ np.array([0.0, 0.0, 1.0])
            else:
                self.vel += accel * self.h
                self.pos += self.vel * self.h
                self.omega += alpha * self.h
                self.q = self.q + 0.5 * self.h * quat_mul(self.q, np.array([0.0, *self.omega]))
                self.q /= np.linalg.norm(self.q)
            self._sense(self.omega, specific)
            self.t += self.h

    @property
    def rpy(self) -> tuple[float, float, float]:
        return euler(self.q)

    @property
    def tilt_rad(self) -> float:
        return math.acos(max(-1.0, min(1.0, rotation(self.q)[2, 2])))


@dataclass
class RigState:
    roll: float = 0.0
    rate: float = 0.0
    hits: int = field(default=0)


class RigBody(_Body):
    """The drone strapped to the one-axis rig: roll only, with the cradle's inertia, bearing
    friction, the small pendulum term left by the ballast, and the stops."""

    def __init__(self, p: Params, pert: Perturbation = NOMINAL, roll0_rad: float = 0.0) -> None:
        super().__init__(p, pert)
        rig = p["rig"]
        self.ixx = p.inertia_kg_m2[0] * pert.inertia_scale + rig["cradle_ixx_kg_m2"]
        self.friction = rig["pivot_friction_nm"]
        self.pendulum = rig["pendulum_nm_per_rad"]
        self.stop = math.radians(rig["stop_angle_deg"])
        self.s = RigState(roll=roll0_rad)
        self.on_ground = False

    def step(self, duty: np.ndarray) -> None:
        target = self._target(np.asarray(duty, dtype=float))
        s = self.s
        for _ in range(SUBSTEPS):
            self.thrust += (target - self.thrust) * (self.h / self.motor_tau)
            torque = self._torque()[0] + self.external_torque[0] - self.pendulum * math.sin(s.roll)
            if abs(s.rate) > 1e-4:
                torque -= math.copysign(self.friction, s.rate)
            elif abs(torque) <= self.friction:
                torque, s.rate = 0.0, 0.0                           # stuck: static friction holds it
            s.rate += torque / self.ixx * self.h
            s.roll += s.rate * self.h
            if abs(s.roll) >= self.stop:                            # the peg meets the end of its slot
                s.roll, s.rate, s.hits = math.copysign(self.stop, s.roll), 0.0, s.hits + 1
            # the IMU sits close to the pivot: it feels gravity through the cradle, turned by the roll
            specific = np.array([0.0, math.sin(s.roll), math.cos(s.roll)])
            self._sense(np.array([s.rate, 0.0, 0.0]), specific)
            self.t += self.h

    @property
    def rpy(self) -> tuple[float, float, float]:
        return (self.s.roll, 0.0, 0.0)

    @property
    def tilt_rad(self) -> float:
        return abs(self.s.roll)
