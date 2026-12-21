# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Servos: Tower Pro MG90S micro servo with its horn, Feetech STS3215 bus servo with both horns and its
cable. Each docstring gives the frame. Sources: SOURCES.md, section "Servos".
"""
import math

import cadquery as cq

from .bits import Bag
from .core import Hole, Part, Point, check_leaves, frame_of, frame_of
from .geom import box, cbox, cut, cylz, lathe, prism, soft, wire

MG = dict(len=22.8, wid=12.2, hgt=22.5, tab_span=32.5, tab_pitch=27.8, tab_t=2.5, tab_z=15.9,
          shaft_from_end=5.9, boss_d=11.8, boss_h=4.0, horn_hub_d=7.6, horn_h=4.5, arm_t=1.6,
          root_w=5.6, tip_w=4.0, arm_len=16.0, holes_r=(10.0, 13.5))


def _horn_arm(hub_d, root_w, tip_w, length, t, z0, angle=0.0):
    """Flat tapered arm from the axis along +x, rounded tip, `t` thick from z0."""
    pts = [(0, -root_w / 2), (length - tip_w / 2, -tip_w / 2), (length - tip_w / 2, tip_w / 2), (0, root_w / 2)]
    arm = prism(pts, z0, t).fuse(cylz(length - tip_w / 2, 0, z0, z0 + t, tip_w)).clean()
    return arm.rotate(cq.Vector(0, 0, 0), cq.Vector(0, 0, 1), angle) if angle else arm


def mg90s(detail="full", horn="single", lead_mm=40.0):
    """Tower Pro MG90S. z = 0 on the underside of the mounting tabs; the output shaft on the z axis
    pointing +z; the case runs along +x (the shaft sits near the -x end); the cable leaves the +x end."""
    m = MG
    b = Bag()
    x0, x1 = -m["shaft_from_end"], m["len"] - m["shaft_from_end"]
    zb, zt = -m["tab_z"], m["hgt"] - m["tab_z"]
    w = m["wid"] / 2
    b.add("plastic_black.case", box(x0, x1, -w, w, zb + 3.0, zt - 4.0))
    b.add("plastic_black.bottom", box(x0, x1, -w, w, zb, zb + 2.9))
    b.add("plastic_black.top", box(x0, x1, -w, w, zt - 3.9, zt))
    xc = (x0 + x1) / 2
    for sx in (1, -1):                                             # the two tabs, outside the case
        hx = xc + sx * m["tab_pitch"] / 2
        end = xc + sx * m["tab_span"] / 2
        tab = box(min(end, x0 if sx < 0 else x1), max(end, x0 if sx < 0 else x1), -w, w, 0.0, m["tab_t"])
        slot = box(hx, hx + 4, -0.6, 0.6, -1, 4) if sx > 0 else box(hx - 4, hx, -0.6, 0.6, -1, 4)
        b.add("plastic_black.tabs", cut(tab, cylz(hx, 0, -1, 4, 2.2), slot))   # hole, slot to the tab end
    holes = [Hole(xc + sx * m["tab_pitch"] / 2, 0.0, 0.0, 2.2, (0, 0, -1), "tab hole, 2 mm screw") for sx in (1, -1)]
    b.add("plastic_black.boss", lathe([(0, zt), (m["boss_d"] / 2, zt), (m["boss_d"] / 2, zt + 1.6),
                                       (3.0, zt + 2.2), (0, zt + 2.2)]))
    b.add("plastic_black.idler", cylz(10.0, 0, zt, zt + 1.2, 6.0))                 # second gear bump
    b.add("brass.spline", cylz(0, 0, zt + 2.2, zt + m["boss_h"], 4.8))
    if detail == "full":
        for sx in (1, -1):
            for sy in (1, -1):
                b.add("steel_dark.screw", cylz(xc + sx * 9.6, sy * 4.4, zb - 0.6, zb, 2.6))
        b.add("wrap_blue.label", box(x0 + 2.0, x1 - 2.0, -w - 0.05, -w, zb + 4.0, -1.0))
    if horn:
        zh = zt + m["boss_h"]
        hub = cylz(0, 0, zh, zh + m["horn_h"], m["horn_hub_d"])
        arms = [_horn_arm(m["horn_hub_d"], m["root_w"], m["tip_w"], m["arm_len"], m["arm_t"], zh, a)
                for a in ({"single": (0,), "double": (0, 180), "cross": (0, 90, 180, 270)}[horn])]
        shape = hub
        for a in arms:
            shape = shape.fuse(a)
        b.add("plastic_white.horn", shape.clean())
        b.add("steel_dark.horn_screw", cylz(0, 0, zh + m["horn_h"], zh + m["horn_h"] + 0.8, 3.8))
        if detail == "full":
            for r in m["holes_r"]:
                b.add("lens", cylz(r, 0, zh + m["arm_t"], zh + m["arm_t"] + 0.02, 1.2))
    zc = zb + 2.0
    for i, f in enumerate(("wire_brown", "wire_red", "wire_orange")):
        y = (i - 1) * 1.1
        b.add(f, wire([(x1 - 0.5, y, zc), (x1 + lead_mm, y, zc)], 1.0))
    b.add("plastic_black.plug", box(x1 + lead_mm, x1 + lead_mm + 14.0, -3.9, 3.9, zc - 1.25, zc + 1.25))
    subs = check_leaves(b.subs(["plastic_black.case"]))
    return Part(
        key="mg90s", title="Tower Pro MG90S micro servo", prefix="ref_",
        frame=frame_of(mg90s.__doc__),
        subs=subs, nominal=(m["tab_span"], m["wid"], None), nominal_src="mg90s", mass_g=13.4,
        mass_src="[measure] the usual listing value",
        holes=holes,
        points={"shaft": Point((0, 0, zt + m["boss_h"]), (0, 0, 1), "horn seat on the spline"),
                "cable": Point((x1, 0, zc), (1, 0, 0))},
        dims={"body_mm": ((m["len"], m["wid"], m["hgt"]), "mg90s"), "tab_span_mm": (m["tab_span"], "mg90s"),
              "tab_hole_pitch_mm": (m["tab_pitch"], "mg90s"), "shaft_from_end_mm": (m["shaft_from_end"], "mg90s [measure]"),
              "boss_mm": ((m["boss_d"], m["boss_h"]), "[measure]")},
        detail=detail, body_leaves=["plastic_black.case", "plastic_black.bottom", "plastic_black.top", "plastic_black.tabs"])


ST = dict(len=45.22, wid=24.72, hgt=35.0, core=29.0, ax=10.11, horn_span=37.25, horn_d=19.2, horn_t=2.6,
          bolt_circle=14.0, spline_d=5.9, rear_d=6.0, rear_proud=4.1, top_along=20.7, top_across=20.5,
          rear_along=24.45, from_horn_end=18.41, conn_x=12.5)


def sts3215(detail="full", rear_horn=True, cable_mm=60.0):
    """Feetech STS3215 bus servo. z = 0 on the output-side cover face; the output axis is the z axis
    (horn up, +z); the case runs along +x away from the horn end; the two 3-pin connectors are on the
    rear face (z = -35) at x = 12.5. A project that used the zancudo frame (origin at mid-height)
    places this part with loc(z=17.5)."""
    s = ST
    b = Bag()
    far = s["len"] - s["ax"]
    W = s["wid"] / 2
    ztop, zmid = 0.0, -s["hgt"] / 2
    zc1, zc0 = zmid + s["core"] / 2, zmid - s["core"] / 2
    b.add("plastic_black.case", soft(box(-s["ax"], far, -W, W, zc0, zc1), 1.0, "|Z"))
    clear = s["horn_d"] + 1.6
    for z0, z1 in ((zc1, ztop), (-s["hgt"], zc0)):
        cover = soft(box(clear / 2 + 0.2, far, -W, W, z0, z1), 1.0, "|Z")
        b.add("plastic_black.cover", cover)
    b.add("plastic_black.ring", lathe([(s["spline_d"] / 2 + 0.6, zc1), (clear / 2 - 0.6, zc1),
                                       (clear / 2 - 0.6, zc1 + 0.8), (s["spline_d"] / 2 + 0.6, zc1 + 0.8)]))
    zh1 = s["horn_span"] / 2 + zmid                     # outer face of the output horn
    b.add("steel.spline", cylz(0, 0, zc1, zh1 - s["horn_t"], s["spline_d"]))
    b.add("alu.horn", cylz(0, 0, zh1 - s["horn_t"], zh1, s["horn_d"]))
    b.add("steel_dark.horn_screw", cylz(0, 0, zh1, zh1 + 0.8, 5.5))
    holes = []
    xc = -s["ax"] + s["from_horn_end"]
    for sx in (1, -1):
        for sy in (1, -1):
            x, y = xc + sx * s["top_along"] / 2, sy * s["top_across"] / 2
            z = ztop if x > clear / 2 + 0.2 else zc1
            holes.append(Hole(x, y, z, 2.0, (0, 0, -1), "output face, 2 mm self-tapping"))
            xr = xc + sx * s["rear_along"] / 2
            holes.append(Hole(xr, y, -s["hgt"] if xr > clear / 2 + 0.2 else zc0, 2.0, (0, 0, 1), "rear face"))
    for h in holes:
        z0, z1 = (h.z, h.z + 0.02) if h.axis[2] < 0 else (h.z - 0.02, h.z)       # decal just proud of the face
        b.add("lens", cylz(h.x, h.y, z0, z1, 1.8))
    if detail == "full":
        for i in range(4):
            a = 45 + 90 * i
            x, y = 7.0 * math.cos(math.radians(a)), 7.0 * math.sin(math.radians(a))
            b.add("lens", cylz(x, y, zh1, zh1 + 0.02, 2.5))
        b.add("wrap_grey.label", box(12.0, far - 5.0, -W - 0.05, -W, zc0 + 6.0, zc1 - 6.0))
    zr = zmid - s["horn_span"] / 2
    if rear_horn:                                        # the idle rear horn hides the rear shaft's end
        b.add("alu.rear_horn", cylz(0, 0, zr, zr + s["horn_t"], s["horn_d"]))
        b.add("steel.rear_shaft", cylz(0, 0, zr + s["horn_t"], zc0, s["rear_d"]))
    else:
        b.add("steel.rear_shaft", cylz(0, 0, zc0 - s["rear_proud"], zc0, s["rear_d"]))
    for sy in (1, -1):                                   # two 5264 sockets on the rear face
        b.add("plastic_white.socket", cbox(s["conn_x"], sy * 4.0, -s["hgt"] - 1.0, 6.0, 7.6, 1.0))
    zb = -s["hgt"] - 1.0 - 4.0
    b.add("plastic_white.plug", cbox(s["conn_x"], 4.0, zb, 5.0, 7.6, 4.0))
    for i, f in enumerate(("wire_white", "wire_red", "wire_black")):
        y = 4.0 + (i - 1) * 2.5
        b.add(f, wire([(s["conn_x"], y, zb), (s["conn_x"], y, zb - 3.0), (s["conn_x"] + cable_mm, y, zb - 3.0)], 1.2))
    subs = check_leaves(b.subs(["plastic_black.case"]))
    return Part(
        key="sts3215", title="Feetech STS3215 bus servo (12 V, 30 kg cm)", prefix="ref_",
        frame=frame_of(sts3215.__doc__),
        subs=subs, nominal=(s["len"], s["wid"], s["hgt"]), nominal_src="sts3215", mass_g=55.0,
        mass_src="sts3215 [measure]",
        holes=holes,
        points={"output": Point((0, 0, zh1), (0, 0, 1), "outer face of the output horn; 4 holes on a 14 mm circle"),
                "rear": Point((0, 0, zmid - s["horn_span"] / 2), (0, 0, -1), "outer face of the rear horn"),
                "connector": Point((s["conn_x"], 0.0, -s["hgt"]), (0, 0, -1))},
        dims={k + "_mm": (v, "sts3215") for k, v in s.items()},
        detail=detail, body_leaves=["plastic_black.case", "plastic_black.cover"])
