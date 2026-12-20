"""The propeller bumper and the fit test piece. Body frame (see cadlib).

A flat part: every feature shares the top face, so it prints upside down with that face on the bed
and nothing needs support.
"""
import math

import cadquery as cq

from cadlib import (BR, GU, HALF, INSERT_D, MO, OVERLAP, PT, RING_R_IN, RING_R_OUT, SEAT_D, Z_GUARD1, box, cyl_z)

CLIP_R_IN = (MO["can_diameter_mm"] - GU["clip_grip_mm"]) / 2
CLIP_R_OUT = CLIP_R_IN + GU["clip_wall_mm"]
Z_RING0 = Z_GUARD1 - GU["ring_height_mm"]
Z_CLIP0 = Z_GUARD1 - GU["clip_height_mm"]
Z_SPOKE0 = Z_GUARD1 - GU["spoke_height_mm"]


def _wedge(half_deg, z0, z1, reach=60.0):
    """A triangle pointing along +x from the origin, half_deg each side."""
    a = math.radians(half_deg)
    pts = [(0, 0), (reach * math.cos(a), -reach * math.sin(a)), (reach * math.cos(a), reach * math.sin(a))]
    return cq.Workplane("XY").polyline(pts).close().extrude(z1 - z0).translate((0, 0, z0))


def clip(z0):
    """A C-shaped ring that snaps onto a motor can from the side. Open towards +x, centred on the origin."""
    ring = cq.Workplane("XY").circle(CLIP_R_OUT).circle(CLIP_R_IN).extrude(GU["clip_height_mm"]).translate((0, 0, z0))
    return ring.cut(_wedge(GU["clip_opening_deg"] / 2, z0 - 1, z0 + GU["clip_height_mm"] + 1))


def ring_unit():
    """One bumper, centred on the origin, with the outward diagonal along +x and the clip open towards -x."""
    ring = cq.Workplane("XY").circle(RING_R_OUT).circle(RING_R_IN).extrude(GU["ring_height_mm"]).translate((0, 0, Z_RING0))
    solid = ring.union(clip(Z_CLIP0).rotate((0, 0, 0), (0, 0, 1), 180.0))
    sp = GU["spoke_width_mm"] / 2
    for ang in GU["spoke_angles_deg"]:
        spoke = box(CLIP_R_IN + GU["clip_wall_mm"] / 2, RING_R_IN + GU["ring_width_mm"] / 2, -sp, sp, Z_SPOKE0, Z_GUARD1)
        solid = solid.union(spoke.rotate((0, 0, 0), (0, 0, 1), ang))
    return solid


def guard():
    """Four bumpers joined where neighbouring rings come closest. One printed part."""
    unit = ring_unit().rotate((0, 0, 0), (0, 0, 1), 45.0).translate((HALF, HALF, 0))    # front left
    solid = unit
    for quarter in (90.0, 180.0, 270.0):
        solid = solid.union(unit.rotate((0, 0, 0), (0, 0, 1), quarter))
    gap = HALF - RING_R_OUT                       # half the gap between two neighbouring rings
    b = GU["bridge_width_mm"] / 2
    for s in (1, -1):
        solid = solid.union(box(-gap - OVERLAP - 1.0, gap + OVERLAP + 1.0, s * HALF - b, s * HALF + b, Z_RING0, Z_GUARD1))
        solid = solid.union(box(s * HALF - b, s * HALF + b, -gap - OVERLAP - 1.0, gap + OVERLAP + 1.0, Z_RING0, Z_GUARD1))
    return solid


def fit_test():
    """Bearing seat, insert hole and motor clip on one small piece. Own frame, flat on z = 0."""
    block = box(0, 34, 0, 16, 0, 8)
    block = block.cut(cyl_z(9, 8, 8 - BR["width_mm"], 9, SEAT_D)).cut(cyl_z(9, 8, -1, 9, 6.2))
    block = block.cut(cyl_z(25, 8, 8 - PT["insert_depth_mm"], 9, PT["insert_hole_mm"]))
    c = clip(0).translate((34 + CLIP_R_OUT + 3, 8, 0))             # open away from the block
    tab = box(34 - OVERLAP, 34 + 3 + GU["clip_wall_mm"] / 2, 7, 9, 0, 2)
    return block.union(tab).union(c)


def insert_boss_ok():
    return PT["insert_boss_mm"] >= 2 * INSERT_D - 1e-9


assert HALF - RING_R_OUT > 0, "neighbouring rings would overlap: joined rings need a different design"
assert all(abs(((a + 180.0) % 360.0) - 180.0) < 150.0 for a in GU["spoke_angles_deg"]), "a spoke points at the centre"
