"""The soldering jig: a tray with a pocket in the shape of the bare drone board. Own frame, flat on z = 0.

The pocket is the board outline from params.toml plus a clearance, and that outline is [measure]:
measure the real board, correct [frame], rebuild, then print.
"""
from cadlib import FR, HALF, JG, MO, box, cyl_z, pcb_outline


def jig():
    side = HALF + JG["pad_margin_mm"]
    top = JG["floor_mm"] + JG["pocket_depth_mm"]
    tray = box(-side, side, -side, side, 0, top)
    tray = tray.cut(pcb_outline(grow=JG["clearance_mm"], z0=JG["floor_mm"], z1=top + 1))
    # thumb notches: lift the board at the middle of its left and right edges
    n = JG["thumb_notch_mm"] / 2
    c = FR["core_size_mm"] / 2
    for s in (1, -1):
        y0, y1 = sorted((s * (c - 2.0), s * (side + 1)))
        tray = tray.cut(box(-n, n, y0, y1, JG["floor_mm"] / 2, top + 1))
    # the motor holes stay open so flux cleaner drains and a finger can push an arm up
    for sx in (1, -1):
        for sy in (1, -1):
            tray = tray.cut(cyl_z(sx * HALF, sy * HALF, -1, top + 1, MO["can_diameter_mm"]))
    # a wall-less corner mark at the front left, so the board always goes in the same way round
    tray = tray.cut(box(side - 6, side + 1, side - 6, side + 1, top - 0.6, top + 1))
    return tray


assert JG["floor_mm"] >= 1.2
