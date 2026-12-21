# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Sensors that see: Slamtec RPLIDAR C1 and ORBBEC Astra Pro.

Each docstring gives the frame. Sources: SOURCES.md, section "Vision".
"""
from .bits import Bag
from .core import Hole, Part, Point, check_leaves, frame_of, frame_of
from .geom import box, cbox, cylz, lathe, rbox, wire, cyl

C1 = dict(base=55.6, base_h=23.1, dome_h=18.2, total=41.3, laser=29.8, hole_sq=43.0, hole_depth=4.0,
          dome_d=52.0, corner_r=6.0)


def rplidar_c1(detail="full", cable_mm=40.0):
    """Slamtec RPLIDAR C1. z = 0 on the underside (the mounting face with four M2.5 threads on a
    43 mm square); the rotating head above; the laser plane at z = 29.8; x is the scanner's forward
    (0 degree) direction [measure: check the arrow on the housing]; the cable leaves at -x."""
    c = C1
    b = Bag()
    h = c["base"] / 2
    b.add("plastic_black.base", rbox(-h, h, -h, h, 0.0, c["base_h"] - 1.0, c["corner_r"]))
    b.add("plastic_grey.trim", rbox(-h + 0.6, h - 0.6, -h + 0.6, h - 0.6, c["base_h"] - 1.0, c["base_h"], c["corner_r"] - 0.6))
    r = c["dome_d"] / 2
    z0, z1 = c["base_h"], c["total"]
    b.add("plastic_black.dome", lathe([(0, z0), (r, z0), (r, z1 - 3.0), (r - 3.0, z1), (0, z1)]))
    b.add("lens.window", lathe([(r, c["laser"] - 3.2), (r + 0.05, c["laser"] - 3.2), (r + 0.05, c["laser"] + 3.2),
                                (r, c["laser"] + 3.2)]))
    holes = [Hole(sx * c["hole_sq"] / 2, sy * c["hole_sq"] / 2, 0.0, 2.5, (0, 0, 1), "M2.5 thread, 4 mm deep")
             for sx in (1, -1) for sy in (1, -1)]
    for hl in holes:
        b.add("lens", cylz(hl.x, hl.y, -0.02, 0.0, 2.5))
    if detail == "full":
        b.add("label", box(h, h + 0.03, -4.0, 4.0, 8.0, 12.0))
        b.add("plastic_white.connector", box(-h - 0.03, -h, -6.0, 6.0, 4.0, 8.0))
        for i, f in enumerate(("wire_red", "wire_black", "wire_yellow", "wire_white")):
            y = -3.0 + i * 2.0
            b.add(f, wire([(-h - 0.03, y, 6.0), (-h - cable_mm, y, 6.0)], 1.0))
    subs = check_leaves(b.subs(["plastic_black.base"]))
    return Part(
        key="rplidar_c1", title="Slamtec RPLIDAR C1 (DTOF)", prefix="ref_",
        frame=frame_of(rplidar_c1.__doc__),
        subs=subs, nominal=(c["base"], c["base"], c["total"]), nominal_src="rplidar_c1", mass_g=110.0,
        mass_src="rplidar_c1", holes=holes,
        points={"laser": Point((0, 0, c["laser"]), (1, 0, 0), "scan plane, 0 degree direction"),
                "cable": Point((-h, 0, 6.0), (-1, 0, 0), "cable exit [measure]")},
        dims={"base_mm": ((c["base"], c["base"], c["base_h"]), "rplidar_c1"), "total_h_mm": (c["total"], "rplidar_c1"),
              "laser_plane_mm": (c["laser"], "rplidar_c1"), "hole_square_mm": (c["hole_sq"], "rplidar_c1"),
              "dome_d_mm": (c["dome_d"], "[measure]")},
        detail=detail, body_leaves=["plastic_black.base", "plastic_grey.trim", "plastic_black.dome"])


AP = dict(len=165.0, depth=48.0, total_h=40.0, head_d=30.0, head_h=30.0, stand_l=60.0, baseline=75.0)


def astra_pro(detail="full", cable_mm=50.0):
    """ORBBEC Astra Pro depth camera on its stand. z = 0 on the stand's underside; the camera looks
    along +x; the long axis along y; the USB cable leaves the back (-x). Window positions [measure]."""
    a = AP
    b = Bag()
    hl, hd = a["len"] / 2, a["head_d"] / 2
    zh = a["total_h"] - a["head_h"]
    b.add("plastic_black.head", rbox(-hd, hd, -hl, hl, zh, a["total_h"], 8.0))
    b.add("plastic_black.stand", rbox(-a["depth"] / 2, a["depth"] / 2, -a["stand_l"] / 2, a["stand_l"] / 2, 0.0, zh - 2.0, 6.0))
    b.add("plastic_black.neck", cbox(0.0, 0.0, zh - 2.0, 12.0, 20.0, 2.0))
    b.add("screen.face", box(hd, hd + 0.05, -hl + 10.0, hl - 10.0, zh + 6.0, a["total_h"] - 6.0))
    zc = zh + a["head_h"] / 2
    for y, d in ((a["baseline"] / 2, 9.0), (-a["baseline"] / 2, 9.0), (-a["baseline"] / 2 + 25.0, 8.0)):
        b.add("lens", cyl((hd + 0.05, y, zc), (1, 0, 0), d, 0.05))       # projector, IR camera, RGB camera
        b.add("alu.bezel", lathe([(d / 2, 0), (d / 2 + 0.8, 0), (d / 2 + 0.8, 0.04), (d / 2, 0.04)],
                                 (hd + 0.05, y, zc), (1, 0, 0)))
    if detail == "full":
        b.add("led", cyl((hd + 0.05, 12.0, zc), (1, 0, 0), 1.6, 0.05))
        b.add("label", box(-hd - 0.03, -hd, -20.0, 20.0, zc - 4.0, zc + 4.0))
    b.add("wire_black", wire([(-hd, 0.0, zc), (-hd - cable_mm, 0.0, zc)], 4.0))
    subs = check_leaves(b.subs(["plastic_black.head"]))
    return Part(
        key="astra_pro", title="ORBBEC Astra Pro depth camera", prefix="ref_",
        frame=frame_of(astra_pro.__doc__),
        subs=subs, nominal=(a["depth"], a["len"], a["total_h"]), nominal_src="astra_pro", mass_g=310.0,
        mass_src="astra_pro (Orbbec, 310 g)",
        points={"optical": Point((hd, -a["baseline"] / 2, zc), (1, 0, 0), "IR camera, depth origin [measure]")},
        dims={"envelope_mm": ((a["len"], a["depth"], a["total_h"]), "astra_pro"),
              "head_mm": ((a["len"], a["head_d"], a["head_h"]), "[measure]"), "baseline_mm": (a["baseline"], "[measure]")},
        detail=detail, body_leaves=["plastic_black.head", "plastic_black.stand", "plastic_black.neck"])
