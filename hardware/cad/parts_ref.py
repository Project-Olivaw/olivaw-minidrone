"""Bought parts as plain reference bodies: the drone itself (body frame) and the rig hardware (world frame).

Nothing here is printed. The drone model is a drawing aid built from params.toml: it is as right as
those numbers are, and most of them are still tagged [measure]. Where a part sits on the board
(the IMU module, the capacitors, the plugs) is NOT known from any source: the silkscreen is the
authority, and these positions exist only so the manual has something to draw.
"""
import math

import cadquery as cq

import parts_lib
from cadlib import (BODY_Z, BR, DK, FR, H, HALF, MO, MOTORS, PR, PT, RG, SCREW_HEAD_D, SCREW_HEAD_H, UP_X0, Z_DECK0,
                    Z_DECK1, Z_DEVKIT1, Z_PCB_BOTTOM, box, cyl_x, cyl_z, pcb_outline, tube_z)
from parts_rig import BALLAST_X, FOOT_HOLE_X, FOOT_HOLE_Y, SLOT_Y, STRAP_X

FOOT_INBOARD = 7.0                  # [measure] a mount leg stands this far towards the centre from the motor axis
HEADER_W = 2.54                     # body width of a single-row header
CAP_D, CAP_H = 6.3, 5.4             # [measure] the electrolytic's can: 6.3 mm from the parts list, the height is a guess
MOTOR_PLUG = (4.0, 3.5, 3.5)        # [measure] MX 1.25 header body, drawing only


def pcb_frame():
    solid = pcb_outline()
    hole = MO["can_diameter_mm"] + 2 * MO["ring_wall_mm"]
    for _, x, y, _ in MOTORS:
        solid = solid.cut(cyl_z(x, y, Z_PCB_BOTTOM - 1, 1, hole))
    return solid


def devkit_bodies():
    """The two female headers the DevKit plugs into (the DevKit itself comes from the parts library)."""
    row = DK["row_spacing_mm"] / 2
    n = DK["pins_per_row"] * DK["pitch_mm"]
    return {name: box(-n / 2, n / 2, s * row - HEADER_W / 2, s * row + HEADER_W / 2, 0, DK["header_height_mm"])
            for name, s in (("blk_header_left", 1), ("blk_header_right", -1))}


def board_bodies():
    """Parts soldered to the drone board. Positions are placeholders: see the module docstring.
    The IMU module and the battery header come from the parts library (parts_lib.py)."""
    c = FR["core_size_mm"] / 2
    out = {
        "blk_cap_1": cyl_z(-c + 5.0, 8.0, 0, CAP_H, CAP_D),
        "blk_cap_2": cyl_z(-c + 5.0, 16.0, 0, CAP_H, CAP_D),
    }
    mx, my, mz = MOTOR_PLUG
    for k, (_, x, y, _) in enumerate(MOTORS, 1):
        sx, sy = (1 if x > 0 else -1), (1 if y > 0 else -1)
        cx, cy = sx * (c - 4.0), sy * (c - 4.0)
        out[f"blk_motor_plug_{k}"] = box(cx - mx / 2, cx + mx / 2, cy - my / 2, cy + my / 2, 0, mz)
    return out


def drone_bodies():
    """name -> solid in the body frame. Motors, propellers, DevKit, IMU, battery and its header are
    library parts (parts_lib.drone); the board, its mount legs, rubber rings, capacitors, motor plugs
    and female headers are ours."""
    out = {"pcb_frame_1": pcb_frame(), **board_bodies(), **devkit_bodies()}
    out.update({name: parts_lib.solid(part, at) for name, (part, at) in parts_lib.drone().items()})
    ring_d = MO["can_diameter_mm"] + 2 * MO["ring_wall_mm"]
    for k, (_, x, y, _) in enumerate(MOTORS, 1):
        out[f"ref_ring_{k}"] = tube_z(x, y, Z_PCB_BOTTOM - 1.2, Z_PCB_BOTTOM - 1.2 + MO["ring_height_mm"], ring_d + 1.6,
                                      MO["can_diameter_mm"])
        d = math.hypot(x, y)
        ux, uy = x / d, y / d
        ft, fw = FR["foot_size_mm"]
        foot = box(-ft / 2, ft / 2, -fw / 2, fw / 2, Z_PCB_BOTTOM - FR["foot_below_pcb_mm"], Z_PCB_BOTTOM)
        foot = foot.rotate((0, 0, 0), (0, 0, 1), math.degrees(math.atan2(uy, ux)))
        out[f"pcb_foot_{k}"] = foot.translate((x - ux * FOOT_INBOARD, y - uy * FOOT_INBOARD, 0))
    return out


def library_world():
    """name -> (Part, loc in the WORLD frame) for every library part in the assembly."""
    lift = cq.Location(cq.Vector(0, 0, BODY_Z))
    out = {name: (part, lift * at) for name, (part, at) in parts_lib.drone().items()}
    out.update(parts_lib.rig(H))
    return out


def prop_discs():
    """The volume each propeller sweeps (not in the assembly: used by the clearance checks)."""
    hub, t = PR["hub_above_pcb_mm"], PR["thickness_mm"]
    return {f"disc_{k}": cyl_z(x, y, hub - t / 2, hub + t / 2, PR["diameter_mm"]) for k, (_, x, y, _) in enumerate(MOTORS, 1)}


def screw_x(x_head, length, outward):
    """M3 button head along x. `x_head` is the seat under the head, `outward` is +1 or -1 (where the head points)."""
    a, b = sorted((x_head, x_head + outward * SCREW_HEAD_H))
    c, d = sorted((x_head, x_head - outward * length))
    return cyl_x(a, b, 0, H, SCREW_HEAD_D).union(cyl_x(c, d, 0, H, 3.0))


def screw_z(x, y, z_head, length, up):
    """M3 button head along z. `up` = +1: the head is above the seat and the thread goes down."""
    a, b = sorted((z_head, z_head + up * SCREW_HEAD_H))
    c, d = sorted((z_head, z_head - up * length))
    return cyl_z(x, y, a, b, SCREW_HEAD_D).union(cyl_z(x, y, c, d, 3.0))


def rig_hardware():
    """name -> solid in the world frame: screws, the ballast screw and the strap, and the bearings and
    inserts from the parts library (parts_lib.rig)."""
    out = {name: parts_lib.solid(part, at) for name, (part, at) in parts_lib.rig(H).items()}
    for k, s in enumerate((1, -1), 1):
        out[f"scr12_axle_{k}"] = screw_x(s * (UP_X0 + BR["width_mm"]), 12.0, s)
    k = 0
    for sx in (1, -1):
        for sy in (1, -1):
            k += 1
            x, y = sx * FOOT_HOLE_X, sy * FOOT_HOLE_Y
            out[f"scr8_base_{k}"] = screw_z(x, y, 2.0, 8.0, -1)
    out["scr16_ballast"] = screw_z(BALLAST_X, 0, Z_DECK0 - RG["ballast_drop_mm"], 16.0, -1)
    # hook-and-loop strap over the middle of the DevKit, through both slots and under the deck
    t, w = 0.8, 5.0
    top = BODY_Z + Z_DEVKIT1 + 2.5                       # over the small parts on the DevKit, behind the radio module
    x0 = STRAP_X - w
    strap = box(x0, x0 + 2 * w, -SLOT_Y - t / 2, SLOT_Y + t / 2, top, top + t)
    for sy in (1, -1):
        strap = strap.union(box(x0, x0 + 2 * w, sy * SLOT_Y - t / 2, sy * SLOT_Y + t / 2, Z_DECK0 - t, top + t))
    strap = strap.union(box(x0, x0 + 2 * w, -SLOT_Y - t / 2, SLOT_Y + t / 2, Z_DECK0 - t - 0.01, Z_DECK0 - 0.01))
    out["stp_strap"] = strap
    return out


assert PT["insert_depth_mm"] <= Z_DECK1 - Z_DECK0 + 1e-9, "the ballast insert must fit the deck"
assert STRAP_X + 5.0 < DK["size_mm"][0] / 2 - DK["module_size_mm"][0], "the strap must sit behind the radio module"
assert HALF > FR["core_size_mm"] / 2
