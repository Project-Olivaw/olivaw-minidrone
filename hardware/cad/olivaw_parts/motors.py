# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Motors and propellers: TT dual-shaft gear motor, JGA25-370 with Hall encoder, NEMA 17 stepper,
8520 coreless motor, 8520 propellers A and B.

Each docstring gives the frame. Sources: SOURCES.md, section "Motors".
"""
import cadquery as cq

from .bits import Bag
from .core import Hole, Part, Point, check_leaves, frame_of
from .geom import box, cbox, cut, cyl, cylz, lathe, many, prism, rot, soft, wire


def _dshaft(p, d, flat_to_centre, length):
    """Round shaft along +z from point p with one flat facing +x, `flat_to_centre` from the axis."""
    x, y, z = p
    return cut(cyl(p, (0, 0, 1), d, length), box(x + flat_to_centre, x + d, y - d, y + d, z - 0.1, z + length + 0.1))


def tt_motor(detail="full"):
    """Yellow TT gear motor, 1:48, dual shaft. Shaft axis along z; z = 0 on the gearbox face with the
    locating peg (the face that bolts to the chassis), the gearbox in z 0..18.6; the motor points to -x,
    the shaft is at x = 0, y = 0; the two through holes are at x = -20.6, y = +-8.8."""
    b = Bag()
    t = 18.6
    gx0, gx1, w = -36.8, 11.5, 22.4
    b.add("plastic_yellow", soft(box(gx0, gx1, -w / 2, w / 2, 0, t), 1.2, "|Z"))
    b.add("plastic_yellow.tab", cut(box(gx1, 16.0, -2.5, 2.5, t / 2 - 1.3, t / 2 + 1.3),
                                    cylz(14.0, 0, 0, t, 3.0)))
    b.add("plastic_yellow.peg", cylz(-11.25, 0.0, -2.0, 0.0, 4.0))
    for z0, z1 in ((-1.0, 0.0), (t, t + 1.0)):
        b.add("plastic_yellow.boss", lathe([(2.8, z0), (4.0, z0), (4.0, z1), (2.8, z1)]))
    holes = [Hole(-20.6, sy * 8.8, 0.0, 3.0, (0, 0, 1), "through, M3 x 30 or longer") for sy in (1, -1)]
    for h in holes:
        for z in (-0.02, t):
            b.add("lens", cylz(h.x, h.y, z, z + 0.02, 3.0))
    # motor: a can flattened to 15.0 across, from the Adafruit model
    can = cut(cyl((gx0, 0.0, t / 2 + 0.3), (-1, 0, 0), 19.9, 15.8),
              box(-60, 0, -15, 15, t / 2 + 0.3 + 7.5, 30), box(-60, 0, -15, 15, -30, t / 2 + 0.3 - 7.5))
    b.add("steel.can", can)
    b.add("plastic_black.endcap", cyl((gx0 - 15.8, 0.0, t / 2 + 0.3), (-1, 0, 0), 9.0, 0.6))
    b.add("brass.bushing", cyl((gx0 - 16.4, 0.0, t / 2 + 0.3), (-1, 0, 0), 2.0, 1.4))
    if detail == "full":
        for sy in (1, -1):
            b.add("copper", box(-49.0, -47.0, sy * 5.0 - 3.0, sy * 5.0 + 3.0, t / 2 + 7.8, t / 2 + 8.2))
    for z0 in (-9.0, t):                                    # the two shaft ends, 5.4 with two flats
        stub = cyl((0, 0, z0), (0, 0, 1), 5.4, 9.0)
        b.add("plastic_white.shaft", cut(stub, box(-5, 5, 1.85, 5, z0 - 0.1, z0 + 9.1), box(-5, 5, -5, -1.85, z0 - 0.1, z0 + 9.1)))
    subs = check_leaves(b.subs(["plastic_yellow"]))
    return Part(
        key="tt_motor", title="TT gear motor 1:48, dual shaft", prefix="ref_",
        frame=frame_of(tt_motor.__doc__),
        subs=subs, nominal=(70.6, 22.4, None), nominal_src="tt_motor", mass_g=30.0, mass_src="[measure] walker CAD",
        holes=holes,
        points={"shaft": Point((0, 0, 0), (0, 0, 1), "axis; 5.4 mm with two flats 3.7 apart [measure]"),
                "peg": Point((-11.25, 0, 0), (0, 0, -1), "locating peg, 4 mm")},
        dims={"gearbox_mm": ((gx1 - gx0, w, t), "tt_motor"), "shaft_mm": ((5.4, 3.7, 36.6), "tt_motor; flats [measure]"),
              "hole_pitch_mm": (17.6, "tt_motor"), "hole_from_shaft_mm": (20.6, "tt_motor")},
        detail=detail, body_leaves=["plastic_yellow", "plastic_yellow.tab", "steel.can", "plastic_black.endcap", "brass.bushing"])


def jga25_370(detail="full", ratio_len=21.0):
    """JGA25-370 gear motor with a Hall encoder. z = 0 on the gearbox face, the output shaft along +z
    (D flat facing +x), the gearbox, can and encoder below; the two M3 holes in the face at y = +-8.5."""
    b = Bag()
    g, c, e = ratio_len, 31.0, 8.7
    b.add("alu.gearbox", lathe([(0, -g), (12.5, -g), (12.5, -0.6), (12.0, 0), (0, 0)]))
    for z in (-g + 4.0, -g + 9.0, -g + 14.0):                 # gear plate seams
        b.add("steel_dark.seam", lathe([(12.5, z), (12.56, z), (12.56, z + 0.4), (12.5, z + 0.4)]))
    b.add("alu.boss", cylz(0, 0, 0, 2.5, 7.0))
    b.add("steel.shaft", _dshaft((0, 0, 2.5), 4.0, 1.5, 12.1 - 2.5))
    holes = [Hole(0.0, sy * 8.5, 0.0, 3.0, (0, 0, -1), "M3 thread") for sy in (1, -1)]
    for h in holes:
        b.add("lens", cylz(h.x, h.y, 0.0, 0.02, 2.6))
    b.add("steel.can", cylz(0, 0, -g - c, -g, 24.0))
    b.add("label.can", lathe([(12.0, -g - c + 6), (12.06, -g - c + 6), (12.06, -g - 6), (12.0, -g - 6)]))
    b.add("plastic_black.endcap", cylz(0, 0, -g - c - 1.5, -g - c, 21.0))
    ze = -g - c - 1.5
    b.add("mask_green.encoder", cylz(0, 0, ze - 1.6, ze, 24.0))
    b.add("plastic_black.magnet", cylz(0, 0, ze - 1.6 - 3.0, ze - 1.6, 12.0))
    b.add("plastic_white.header", cbox(0.0, -9.0, ze - 1.6 - 5.0, 12.0, 4.5, 5.0))
    if detail == "full":
        b.add("chip", cbox(6.5, 4.0, ze - 1.6 - 1.0, 2.0, 2.0, 1.0))
        b.add("chip", cbox(-6.5, 4.0, ze - 1.6 - 1.0, 2.0, 2.0, 1.0))
        cols = ["wire_red", "wire_black", "wire_yellow", "wire_white", "wire_brown", "wire_orange"]
        for i, f in enumerate(cols):
            x = -5.0 + i * 2.0
            b.add(f, wire([(x, -9.0, ze - 6.6), (x, -9.0, ze - 22.0)], 0.9))
    subs = check_leaves(b.subs(["alu.gearbox"]))
    return Part(
        key="jga25_370", title="JGA25-370 gear motor with Hall encoder", prefix="ref_",
        frame="z = 0 on the gearbox face; output shaft along +z with its D flat facing +x; gearbox, can and "
              "encoder below (-z); the face's two M3 holes at y = +-8.5; encoder lead at -y",
        subs=subs, nominal=(25.0, 25.0, None), nominal_src="jga25_370", mass_g=96.0, mass_src="jga25_370 [measure]",
        holes=holes,
        points={"shaft": Point((0, 0, 0), (0, 0, 1), "4 mm D shaft, 3.5 across the flat")},
        dims={"gearbox_mm": ((25.0, g), "jga25_370"), "can_mm": ((24.0, c), "jga25_370"), "encoder_mm": (e, "jga25_370"),
              "shaft_mm": ((4.0, 3.5, 12.1), "jga25_370"), "face_holes_mm": (17.0, "jga25_370")},
        detail=detail, body_leaves=["alu.gearbox", "steel.can"])


def nema17(detail="full", body=40.0):
    """NEMA 17 stepper, 34 to 48 mm body. z = 0 on the mounting face, pilot and shaft along +z with the
    D flat facing +x, the body below; the four M3 holes on a 31 mm square; connector on the -y side."""
    f, pitch, ch = 42.3, 31.0, 4.2
    b = Bag()

    def sq(z0, z1, inset=0.0, chamfer=ch):
        h = f / 2 - inset
        c = chamfer + inset * 0.4
        pts = [(-h + c, -h), (h - c, -h), (h, -h + c), (h, h - c), (h - c, h), (-h + c, h), (-h, h - c), (-h, -h + c)]
        return prism(pts, z0, z1 - z0)
    cap = 9.0 if body >= 34 else body / 4
    b.add("alu_black.front", sq(-cap, 0.0))
    b.add("alu_black.back", sq(-body, -body + cap))
    zs = [-cap - i * (body - 2 * cap) / 4 for i in range(5)]   # the stack in four packs with seams between
    for i in range(4):
        z1 = zs[i] - (0.15 if i else 0.0)
        z0 = zs[i + 1] + (0.15 if i < 3 else 0.0)
        b.add("steel.stack", sq(z0, z1, inset=0.5))
        if i < 3:
            b.add("steel_dark.seam", sq(zs[i + 1] - 0.15, zs[i + 1] + 0.15, inset=0.42))
    b.add("alu_black.pilot", cylz(0, 0, 0, 2.0, 22.0))
    b.add("steel.shaft", _dshaft((0, 0, 2.0), 5.0, 2.0, 22.0))
    holes = [Hole(sx * pitch / 2, sy * pitch / 2, 0.0, 3.0, (0, 0, -1), "M3, 4.5 deep [measure]")
             for sx in (1, -1) for sy in (1, -1)]
    for h in holes:
        b.add("lens", cylz(h.x, h.y, 0.0, 0.02, 2.6))
        b.add("steel_dark.screw", cylz(h.x, h.y, -body - 1.6, -body, 5.5))
    b.add("plastic_white.connector", cbox(0.0, -f / 2 - 2.6, -body + 1.0, 13.0, 5.2, 6.0))
    if detail == "full":
        b.add("label", cbox(0.0, 0.0, -body - 0.03, 24.0, 18.0, 0.03))
    subs = check_leaves(b.subs(["alu_black.front", "steel.stack", "alu_black.back"]))
    return Part(
        key="nema17", title=f"NEMA 17 stepper, {body:g} mm body", prefix="ref_",
        frame="z = 0 on the mounting face; pilot and shaft along +z with the D flat facing +x; body below; "
              "M3 holes on a 31 mm square; connector on the -y face near the back",
        subs=subs, nominal=(f, f, None), nominal_src="nema17", mass_g=280.0, mass_src="[measure] typical, 40 mm body",
        holes=holes,
        points={"shaft": Point((0, 0, 0), (0, 0, 1), "5 mm, 24 mm long, D flat 2.0 from the axis [measure]"),
                "connector": Point((0.0, -f / 2 - 5.2, -body + 4.0), (0, -1, 0))},
        dims={"face_mm": (f, "nema17"), "hole_pitch_mm": (pitch, "nema17"), "pilot_mm": ((22.0, 2.0), "nema17"),
              "shaft_mm": ((5.0, 24.0), "nema17"), "body_mm": (body, "[measure] 34 to 48")},
        detail=detail, body_leaves=["alu_black.front", "steel.stack", "alu_black.back"])


def coreless_8520(detail="full", lead_mm=40.0, wires=("wire_red", "wire_black")):
    """8520 coreless motor. z = 0 on the top of the can, the 1 mm shaft along +z, the can below; the leads
    leave the bottom cap at +x."""
    b = Bag()
    d, L = 8.5, 20.0
    b.add("steel.can", lathe([(0, -L), (d / 2 - 0.3, -L), (d / 2, -L + 0.3), (d / 2, -0.4), (d / 2 - 0.4, 0), (0, 0)]))
    b.add("brass.bushing", cylz(0, 0, 0, 0.6, 2.4))
    b.add("steel.shaft", cylz(0, 0, 0.6, 5.0, 1.0))
    b.add("plastic_black.endcap", cylz(0, 0, -L - 1.2, -L, 7.6))
    for i, f in enumerate(wires):
        y = (i - 0.5) * 1.2
        b.add(f, wire([(1.5, y, -L - 0.8), (4.0, y, -L - 2.0), (4.0 + lead_mm, y, -L - 2.0)], 0.7))
    subs = check_leaves(b.subs(["steel.can"]))
    return Part(
        key="coreless_8520", title="8520 coreless motor (8.5 x 20 mm)", prefix="ref_",
        frame="z = 0 on the top of the can; shaft along +z; can below; leads out of the bottom towards +x",
        subs=subs, nominal=(d, d, None), nominal_src="coreless_8520", mass_g=5.0, mass_src="[measure] typical 8520",
        points={"shaft": Point((0, 0, 0), (0, 0, 1), "1.0 mm shaft, 5 mm long")},
        dims={"can_mm": ((d, L), "coreless_8520"), "shaft_mm": ((1.0, 5.0), "coreless_8520")},
        detail=detail, body_leaves=["steel.can"])


def _prop(key, hand, diameter, finish, detail):
    """Two-blade press-on propeller. hand +1: A (the blades rise towards +x... counter-clockwise
    seen from above), -1: B, the mirror image."""
    R, hub = diameter / 2, 5.0
    b = Bag()
    b.add(finish, lathe([(0.5, -1.5), (hub / 2, -1.5), (hub / 2, 2.5), (hub / 2 - 0.6, 3.0), (0.5, 3.0)]))
    pts = []
    n = 14
    for i in range(n + 1):                       # leading edge, root to tip
        r = hub / 2 - 0.3 + (R - hub / 2 + 0.3) * i / n
        s = r / R
        chord = 3.6 + 9.0 * s * (1 - s) * 1.6 - (2.2 * s ** 6)
        pts.append((r, chord * 0.62))
    for i in range(n, -1, -1):                   # trailing edge, tip to root
        r = hub / 2 - 0.3 + (R - hub / 2 + 0.3) * i / n
        s = r / R
        chord = 3.6 + 9.0 * s * (1 - s) * 1.6 - (2.2 * s ** 6)
        pts.append((r, -chord * 0.38))
    blade = prism(pts, -0.35, 0.7)               # planform in x (span) and y (chord), 0.7 thick
    blade = rot(blade, "x", hand * 14.0).translate(cq.Vector(0, 0, 0.6))
    blades = [blade, rot(blade, "z", 180)]
    if hand < 0:
        blades = [s.mirror("YZ") for s in blades]
    b.add(finish, many(blades))
    b.add("lens.bore", cylz(0, 0, 3.0, 3.02, 0.95))
    subs = check_leaves(b.subs([finish]))
    letter = "A" if hand > 0 else "B"
    return Part(
        key=key, title=f"Propeller {letter} for 8520 motors, {diameter:g} mm", prefix="ref_",
        frame="origin on the axis at the hub's lower face plus 1.5 mm (the hub spans z -1.5..3.0); blades in "
              "the x-y plane; press onto the motor shaft along -z",
        subs=subs, nominal=(diameter, None, None), nominal_src="prop_8520", mass_g=0.8, mass_src="[measure]",
        points={"bore": Point((0, 0, -1.5), (0, 0, -1), "0.95 mm bore for a 1 mm shaft [measure]")},
        dims={"diameter_mm": (diameter, "prop_8520"), "hand": (letter, "A and B turn opposite ways")},
        detail=detail, body_leaves=[finish])


def prop_8520_a(detail="full", diameter=65.0, finish="prop_black"):
    return _prop("prop_8520_a", +1, diameter, finish, detail)


def prop_8520_b(detail="full", diameter=65.0, finish="prop_red"):
    return _prop("prop_8520_b", -1, diameter, finish, detail)

