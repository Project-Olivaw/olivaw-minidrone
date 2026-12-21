"""Bought parts taken from the makerkit's CAD parts library (`olivaw_parts`), placed where the old
reference boxes were. Each entry is (Part, placement); `body` placements are in the drone's BODY
frame, `world` placements in the rig's WORLD frame (see cadlib.py).

The assembly STEP gets one sub-assembly per placed part (`ref_motor_1/steel.can` ...), so the
manual draws each piece in its real colour. The checks in build.py see the same geometry as one
compound. Where the library model and our params.toml disagree, CAD_REPORT.md says so.
"""
import dataclasses
import math

import cadquery as cq
import olivaw_parts as op

from cadlib import BA, DK, MOTORS, P, PR, UP_X0, Z_BAT0, Z_CAN1, Z_DECK0, Z_DEVKIT0
from parts_rig import BALLAST_X, BASE_T, FOOT_HOLE_X, FOOT_HOLE_Y

HUB_MID = 0.75                      # the library propeller's hub spans z -1.5 .. 3.0 about its origin
MOTOR_LEAD_MM = 1.5                 # stub only: the real leads run up to the plugs, which we do not model
BAT_LEAD_MM = 12.0                  # the battery lead runs out at the tail; its plug is shown unplugged
PLUG_AT = (-20.0, -8.0)             # [measure] U2, the battery header, at the tail: the old drawing position
IMU_LIFT_MM = 1.0                   # the module stands on its soldered pins, as in the old drawing
WIRES = {"black and white": ("wire_black", "wire_white"), "red and blue": ("wire_red", "wire_white")}
PROP_FINISH = {"A": "prop_black", "B": "prop_red"}       # [measure] the kit's real propeller colours


def ph_header():
    """The JST PH 2.0 top-entry header alone (the library's pair without the plug and its wires)."""
    pair = op.get("jst_ph2", kind="pair")
    keep = [(leaf, s) for leaf, s in pair.subs if leaf in ("plastic_ivory.header", "gold")]
    return dataclasses.replace(pair, key="jst_ph2_header", title="JST PH 2.0 header, 2 pins", subs=keep,
                               body_leaves=["plastic_ivory.header"])


def drone():
    """name -> (Part, loc in the BODY frame)."""
    out = {}
    for k, (m, (_, x, y, spin)) in enumerate(zip(P["motor"], MOTORS), 1):
        towards_centre = math.degrees(math.atan2(-y, -x))
        motor = op.get("coreless_8520", lead_mm=MOTOR_LEAD_MM, wires=WIRES[m["wires"]])
        out[f"ref_motor_{k}"] = (motor, op.loc(x, y, Z_CAN1, rz=towards_centre))
        # Library prop "a" is the counter-clockwise blade, "b" the clockwise one. The kit letters them
        # the other way round (its B turns counter-clockwise): we place by the way the motor turns.
        key = "prop_8520_a" if spin > 0 else "prop_8520_b"
        prop = op.get(key, diameter=PR["diameter_mm"], finish=PROP_FINISH[m["prop"]])
        out[f"ref_prop_{k}"] = (prop, op.loc(x, y, PR["hub_above_pcb_mm"] - HUB_MID, rz=20.0 + 70.0 * spin))
    devkit = op.get("esp32_devkit_v1", usb="micro", bridge="ch340")
    out["pcb_devkit"] = (devkit, op.loc(0.0, 0.0, Z_DEVKIT0))
    out["pcb_imu"] = (op.get("gy6500"), op.loc(0.0, 0.0, IMU_LIFT_MM))
    out["ref_bat_plug"] = (ph_header(), op.loc(PLUG_AT[0], PLUG_AT[1], 0.0, rz=90.0))
    bx, by, bz = BA["size_mm"]
    pack = op.get("lipo_1s_ph", size=(bx, by, bz), mass_g=BA["mass_g"], lead_mm=BAT_LEAD_MM)
    out["bat_pack"] = (pack, op.loc(0.0, 0.0, Z_BAT0, rz=180.0))
    return out


def rig(axis_z):
    """name -> (Part, loc in the WORLD frame): the two 623ZZ bearings and the seven M3 inserts."""
    out = {}
    for k, s in enumerate((1, -1), 1):
        out[f"brg_623_{k}"] = (op.get("bearing_623zz"), op.loc(s * UP_X0, 0.0, axis_z, ry=90.0 * s))
        out[f"ins_axle_{k}"] = (op.get("m3_insert"), op.loc(s * UP_X0, 0.0, axis_z, ry=90.0 * s))
    k = 0
    for sx in (1, -1):
        for sy in (1, -1):
            k += 1
            out[f"ins_base_{k}"] = (op.get("m3_insert"), op.loc(sx * FOOT_HOLE_X, sy * FOOT_HOLE_Y, BASE_T, rx=180.0))
    out["ins_ballast"] = (op.get("m3_insert"), op.loc(BALLAST_X, 0.0, Z_DECK0, rx=180.0))
    return out


def solid(part, at):
    """The placed part as a Workplane, so build.py's checks treat it like the old boxes."""
    return cq.Workplane("XY").newObject([part.compound(at)])


def mismatches():
    """Where a library model's outline differs from params.toml by more than 0.3 mm: lines for CAD_REPORT.md."""
    rows = []
    dev = op.get("esp32_devkit_v1").body_envelope
    imu = op.get("gy6500").body_envelope
    for label, ours, lib in (("DevKit length", DK["size_mm"][0], dev[1] - dev[0]),
                             ("DevKit width", DK["size_mm"][1], dev[3] - dev[2]),
                             ("IMU module length", P["imu"]["module_size_mm"][0], imu[1] - imu[0]),
                             ("IMU module width", P["imu"]["module_size_mm"][1], imu[3] - imu[2])):
        if abs(ours - lib) > 0.3:
            rows.append(f"{label}: params.toml {ours:g} mm, library model {lib:.1f} mm")
    return rows
