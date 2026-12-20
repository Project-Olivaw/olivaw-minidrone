"""`hardware/params.toml` and what follows from it: mass, inertia, the motor layout.

Every number here inherits the [measure] tags of the file: the inertia is a sum of estimated
masses at estimated positions. docs/derivations/01-quadrotor-dynamics.md works it by hand.
"""

from __future__ import annotations

import math
import tomllib
from dataclasses import dataclass
from functools import cached_property
from pathlib import Path
from typing import Any

from mini_sim import PARAMS_TOML

G = 9.80665


@dataclass(frozen=True)
class Motor:
    name: str
    x_m: float
    y_m: float
    spin: int          # +1 counter-clockwise seen from above


@dataclass(frozen=True)
class Params:
    raw: dict[str, Any]
    with_guard: bool = True

    def __getitem__(self, key: str) -> dict[str, Any]:
        return self.raw[key]

    @cached_property
    def half_m(self) -> float:
        return self.raw["frame"]["motor_square_mm"] / 2000.0

    @cached_property
    def motors(self) -> list[Motor]:
        h = self.half_m
        return [Motor(m["name"], m["sign_xy"][0] * h, m["sign_xy"][1] * h, m["spin"]) for m in self.raw["motor"]]

    @cached_property
    def corner_mass_kg(self) -> float:
        """What sits at each arm tip: motor, its mount leg and rubber ring, the propeller."""
        mo = self.raw["motors"]
        return (mo["mass_g"] + mo["mount_mass_g"] + self.raw["props"]["mass_g"]) / 1000.0

    @cached_property
    def mass_kg(self) -> float:
        m = self.raw["mass"]
        guard = m["guard_g"] if self.with_guard else 0.0
        return (m["pcb_g"] + m["devkit_g"] + self.raw["battery"]["mass_g"] + guard) / 1000.0 + 4 * self.corner_mass_kg

    @cached_property
    def inertia_kg_m2(self) -> tuple[float, float, float]:
        """Ixx, Iyy, Izz about the centre: core plate, four arm rods, corner masses, battery, DevKit, guard hoops."""
        f, h = self.raw["frame"], self.half_m
        a = f["core_size_mm"] / 1000.0
        r0, r1 = a / 2 * math.sqrt(2), h * math.sqrt(2)                       # an arm runs from the core corner to the motor
        arm_area = 4 * (r1 - r0) * f["arm_width_mm"] / 1000.0
        pcb = self.raw["mass"]["pcb_g"] / 1000.0
        m_arms = pcb * arm_area / (arm_area + a * a) * 0.5                      # half weight: the core carries the parts
        m_core = pcb - m_arms
        rod = (r1**3 - r0**3) / (3 * (r1 - r0))                                # mean r^2 along a rod
        izz = m_core * a * a / 6 + m_arms * rod + 4 * self.corner_mass_kg * 2 * h * h
        ixx = m_core * a * a / 12 + m_arms * rod / 2 + 4 * self.corner_mass_kg * h * h
        bx, by, bz = (v / 1000.0 for v in self.raw["battery"]["size_mm"])
        mb = self.raw["battery"]["mass_g"] / 1000.0
        zb = -(f["pcb_thickness_mm"] + self.raw["battery"]["top_below_pcb_mm"] + self.raw["battery"]["size_mm"][2] / 2) / 1000.0
        ixx_b = mb * (by * by + bz * bz) / 12 + mb * zb * zb
        iyy_b = mb * (bx * bx + bz * bz) / 12 + mb * zb * zb
        izz_b = mb * (bx * bx + by * by) / 12
        dk = self.raw["devkit"]
        md, (dx, dy, _) = self.raw["mass"]["devkit_g"] / 1000.0, (v / 1000.0 for v in dk["size_mm"])
        zd = dk["standoff_mm"] / 1000.0
        ixx_b += md * dy * dy / 12 + md * zd * zd                               # the DevKit: a plate above the board
        iyy_b += md * dx * dx / 12 + md * zd * zd
        izz_b += md * (dx * dx + dy * dy) / 12
        ixx_g = izz_g = 0.0
        if self.with_guard:
            mg = self.raw["mass"]["guard_g"] / 4000.0                           # one hoop, as a thin ring
            R = (self.raw["props"]["diameter_mm"] / 2 + self.raw["guard"]["prop_clearance_mm"]) / 1000.0
            ixx_g, izz_g = 4 * mg * (R * R / 2 + h * h), 4 * mg * (R * R + 2 * h * h)
        return ixx + ixx_b + ixx_g, ixx + iyy_b + ixx_g, izz + izz_b + izz_g

    @cached_property
    def max_thrust_n(self) -> float:
        return self.raw["motors"]["max_thrust_n"]

    @cached_property
    def hover_fraction(self) -> float:
        """Share of the total thrust needed to hover."""
        return self.mass_kg * G / (4 * self.max_thrust_n)

    def thrust_from_duty(self, duty: float) -> float:
        a = self.raw["motors"]["thrust_linear_fraction"]
        d = min(max(duty, 0.0), 1.0)
        return self.max_thrust_n * (a * d + (1 - a) * d * d)

    def duty_from_thrust(self, thrust_n: float) -> float:
        a = self.raw["motors"]["thrust_linear_fraction"]
        u = min(max(thrust_n / self.max_thrust_n, 0.0), 1.0)
        b = 1 - a
        return u if b < 1e-3 else (-a + math.sqrt(a * a + 4 * b * u)) / (2 * b)


def load(path: Path = PARAMS_TOML, with_guard: bool = True) -> Params:
    return Params(tomllib.loads(path.read_text()), with_guard)
