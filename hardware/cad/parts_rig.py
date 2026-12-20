"""The one-axis tether rig: base, two uprights, the cradle and its pad. World frame (see cadlib).

The idea and most of the geometry come from olivaw-drone/hardware/cad/parts_rig.py; here the deck
carries the battery, which hangs under the board, and the strap goes over the DevKit.
"""
import math

import cadquery as cq

from cadlib import (BODY_Z, FR, H, OVERLAP, PLATE_X0, PLATE_X1, PT, RG, SCREW_HEAD_D, SEAT_D, STOP_HALF_DEG, UP_X,
                    UP_X0, UP_X1, Z_BAT0, Z_DECK0, Z_DECK1, BR, box, cyl_x, cyl_z)

BASE_L, BASE_W, BASE_T = RG["base_size_mm"]
FOOT_X0, FOOT_H, FOOT_HOLE_Y = UP_X1 - 12.0, 8.0, 15.0      # upright foot: 12 mm deep, flush with the outer face
FOOT_HOLE_X = (FOOT_X0 + UP_X1) / 2
PEG_Z = H + RG["stop_peg_radius_mm"]
TOP_Z = PEG_Z + RG["stop_peg_diameter_mm"] / 2 + 3.5
STRAP_X = -6.0                                              # the strap crosses the DevKit behind its radio module
WING_X, WING_Y = 8.0, FR["core_size_mm"] / 2 + 6.5          # strap wings reach past the edge of the board
BALLAST_X = 32.0                                            # on the spine, clear of the strap
SLOT_Y = FR["core_size_mm"] / 2 + 2.5                       # centre line of a strap slot


def base():
    plate = box(-BASE_L / 2, BASE_L / 2, -BASE_W / 2, BASE_W / 2, 0, BASE_T)
    for sx in (1, -1):
        for sy in (1, -1):
            x, y = sx * FOOT_HOLE_X, sy * FOOT_HOLE_Y
            plate = plate.cut(cyl_z(x, y, -1, BASE_T + 1, PT["m3_clearance_mm"]))
            plate = plate.cut(cyl_z(x, y, -1, 2.0, SCREW_HEAD_D + 0.5))             # head recess, from below
            plate = plate.cut(cyl_z(sx * 60.0, sy * (BASE_W / 2 - 8), -1, BASE_T + 1, 4.5))   # screw or clamp it down
    return plate


def upright():
    """The upright at +x. The other one is the same part turned half a turn about z."""
    hw, top = RG["upright_width_mm"] / 2, 10.0
    profile = [(-hw, BASE_T), (hw, BASE_T), (hw, BASE_T + FOOT_H), (top, TOP_Z), (-top, TOP_Z), (-hw, BASE_T + FOOT_H)]
    plate = cq.Workplane("YZ").polyline(profile).close().extrude(UP_X1 - UP_X0).translate((UP_X0, 0, 0))
    solid = plate.union(box(FOOT_X0, UP_X1, -hw, hw, BASE_T, BASE_T + FOOT_H))
    solid = solid.cut(cyl_x(UP_X0 - 1, UP_X0 + BR["width_mm"], 0, H, SEAT_D))        # bearing seat, open inwards
    solid = solid.cut(cyl_x(UP_X0, UP_X1 + 1, 0, H, SCREW_HEAD_D + 0.5))             # the axle screw head lives here
    for sy in (1, -1):
        solid = solid.cut(cyl_z(FOOT_HOLE_X, sy * FOOT_HOLE_Y, BASE_T - 1, BASE_T + PT["insert_depth_mm"] + 0.5, PT["insert_hole_mm"]))
    peg = cyl_x(UP_X0 - 5.0, UP_X0 + OVERLAP, 0, PEG_Z, RG["stop_peg_diameter_mm"])   # runs in the cradle's arc slot
    return solid.union(peg)


def _arc_slot(x0, x1):
    r, half = RG["stop_peg_radius_mm"], RG["stop_peg_diameter_mm"] / 2 + 0.3
    ring = cq.Workplane("YZ").circle(r + half).circle(r - half).extrude(x1 - x0).translate((x0, 0, H))
    a, reach = math.radians(STOP_HALF_DEG), 80.0
    wedge = cq.Workplane("YZ").polyline([(0, 0), (-reach * math.sin(a), reach * math.cos(a)),
                                         (reach * math.sin(a), reach * math.cos(a))]).close().extrude(x1 - x0)
    return ring.intersect(wedge.translate((x0, 0, H)))


def cradle():
    """Spine, deck with strap wings, and two end plates that carry the pivot inserts and the stop slots."""
    sw, (dx, dy) = RG["spine_width_mm"] / 2, RG["deck_size_mm"]
    solid = box(-PLATE_X1, PLATE_X1, -sw, sw, Z_DECK0, Z_DECK1)
    solid = solid.union(box(-dx / 2, dx / 2, -dy / 2, dy / 2, Z_DECK0, Z_DECK1))
    solid = solid.union(box(STRAP_X - WING_X, STRAP_X + WING_X, -WING_Y, WING_Y, Z_DECK0, Z_DECK1))
    sl_t, sl_l = RG["strap_slot_mm"]
    for sy in (1, -1):
        solid = solid.cut(box(STRAP_X - sl_l / 2, STRAP_X + sl_l / 2, sy * SLOT_Y - sl_t / 2, sy * SLOT_Y + sl_t / 2, Z_DECK0 - 1, Z_DECK1 + 1))
    solid = solid.cut(cyl_z(BALLAST_X, 0, Z_DECK0 - 1, Z_DECK1 + 1, PT["insert_hole_mm"]))   # ballast insert, from below
    plate = box(PLATE_X0, PLATE_X1, -16, 16, Z_DECK0, TOP_Z + 1.0)
    plate = plate.union(cyl_x(PLATE_X1 - OVERLAP, UP_X0, 0, H, 6.4))                 # boss: touches the inner ring only
    plate = plate.cut(cyl_x(PLATE_X0 - 1, UP_X0 + 1, 0, H, PT["insert_hole_mm"]))    # pivot insert
    plate = plate.cut(_arc_slot(PLATE_X0 - 1, PLATE_X1 + 1))
    solid = solid.union(plate).union(plate.mirror("YZ"))
    return solid


def pad():
    """TPU sheet between the deck and the underside of the battery."""
    dx, dy = RG["deck_size_mm"]
    return box(-dx / 2, dx / 2, -dy / 2, dy / 2, Z_DECK1, BODY_Z + Z_BAT0)


def placed_upright(side):
    return upright() if side > 0 else upright().rotate((0, 0, 0), (0, 0, 1), 180.0)


assert UP_X1 <= BASE_L / 2, "the uprights must stand on the base"
