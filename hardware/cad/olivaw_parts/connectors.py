# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Wire connectors and the rocker switch: XT60 male and female, JST PH 2.0, Molex PicoBlade (MX1.25).

Frame of a cable connector: the mating face at x = 0, the connector mates towards +x, its wires leave
at -x; the flat underside at z = 0, centred in y. XT60: the two chamfered corners (polarity) at +y.
To mate a female with a male, turn the female 180 degrees about the y axis and lift it by its height:
then both chamfers are at +y and the faces meet. Sources: SOURCES.md, section "Connectors".
"""
import cadquery as cq

from .bits import Bag
from .core import Part, Point, check_leaves
from .geom import box, cbox, cut, cyl, wire

XT60_W, XT60_H = 15.7, 8.1           # XT60H listing; Amass XT60W-F drawing 15.5 x 8.1
XT60_PITCH, XT60_PIN = 7.2, 3.5      # [measure] contact centres; 3.5 mm bullets
XT60_CH = 2.6                        # [measure] polarity chamfer


def _xt60_profile(w=XT60_W, h=XT60_H, ch=XT60_CH):
    """Cross-section in the (y, z) plane with the chamfers at +y."""
    hw = w / 2
    return [(-hw, 0), (hw - ch, 0), (hw, ch), (hw, h - ch), (hw - ch, h), (-hw, h)]


def _along_x(points, x0, length):
    """Extrude a (y, z) polygon from x = x0 along +x."""
    s = cq.Workplane("YZ").workplane(offset=x0).polyline(points).close().extrude(length).val()
    return s


def _leads(b, x_end, pts_yz, length, d, finishes, down=0.0):
    """Wires leaving the back of a connector along -x."""
    for (y, z), f in zip(pts_yz, finishes):
        b.add(f, wire([(x_end, y, z), (x_end - length, y, z - down)], d))


def xt60_female(detail="full", lead_mm=25.0, gauge_d=3.4):
    """Amass XT60(H) female, the battery side: recessed sockets, wire cups at the back."""
    b = Bag()
    L = 16.0
    prof = _xt60_profile()
    b.add("plastic_yellow", _along_x(prof, -L, L))
    for y in (-XT60_PITCH / 2, XT60_PITCH / 2):
        b.add("lens", cyl((0.0, y, XT60_H / 2), (1, 0, 0), 4.6, 0.04))           # socket mouths
        b.add("gold", cyl((0.04, y, XT60_H / 2), (1, 0, 0), 2.2, 0.02))           # contact seen inside
    if detail == "full":
        b.add("label", cbox(-8.0, 0.0, XT60_H, 4.0, 3.0, 0.03))                   # moulded + and - marks
    if lead_mm > 0:
        _leads(b, -L, [(XT60_PITCH / 2, XT60_H / 2), (-XT60_PITCH / 2, XT60_H / 2)], lead_mm, gauge_d,
               ["lead_red", "lead_black"])
    subs = check_leaves(b.subs(["plastic_yellow"]))
    return Part(
        key="xt60_female", title="XT60 female (battery side)", prefix="ref_",
        frame=__doc__.split("\n\n")[1].replace("\n", " "),
        subs=subs, nominal=(L, XT60_W, XT60_H), nominal_src="xt60", mass_g=4.0, mass_src="[measure]",
        points={"mate": Point((0.0, 0.0, XT60_H / 2), (1, 0, 0), "mating face centre"),
                "red": Point((0.0, XT60_PITCH / 2, XT60_H / 2), (1, 0, 0), "+ contact (chamfered side)")},
        dims={"section_mm": ((XT60_W, XT60_H), "xt60"), "length_mm": (L, "[measure]"),
              "contact_pitch_mm": (XT60_PITCH, "[measure]"), "contact_dia_mm": (XT60_PIN, "xt60")},
        detail=detail, body_leaves=["plastic_yellow"])


def xt60_male(detail="full", lead_mm=25.0, gauge_d=3.4):
    """Amass XT60 male, the device side: a hollow shroud around two 3.5 mm pins."""
    b = Bag()
    L, S, wall = 11.0, 5.0, 0.9          # [measure] body behind the shroud, shroud depth, wall
    prof = _xt60_profile(XT60_W + 2 * wall, XT60_H + 2 * wall, XT60_CH + wall * 0.6)
    prof = [(y, z - wall) for y, z in prof]
    outer = _along_x(prof, -L, L + S)
    inner = _along_x([(y, z) for y, z in _xt60_profile(XT60_W + 0.3, XT60_H + 0.3, XT60_CH)], 0.0, S + 1.0)
    body = cut(outer, inner.translate(cq.Vector(0, 0, -0.15)))
    b.add("plastic_yellow", body.translate(cq.Vector(0, 0, wall)))
    for y in (-XT60_PITCH / 2, XT60_PITCH / 2):
        b.add("gold", cyl((0.0, y, XT60_H / 2 + wall), (1, 0, 0), XT60_PIN, S - 0.5))
    if lead_mm > 0:
        _leads(b, -L, [(XT60_PITCH / 2, XT60_H / 2 + wall), (-XT60_PITCH / 2, XT60_H / 2 + wall)], lead_mm, gauge_d,
               ["lead_red", "lead_black"])
    subs = check_leaves(b.subs(["plastic_yellow"]))
    return Part(
        key="xt60_male", title="XT60 male (device side)", prefix="ref_",
        frame=__doc__.split("\n\n")[1].replace("\n", " ") + " The male's front face is the shroud's rim.",
        subs=subs, nominal=(L + S, XT60_W + 2 * wall, XT60_H + 2 * wall), nominal_src="xt60",
        mass_g=4.0, mass_src="[measure]",
        points={"mate": Point((S, 0.0, XT60_H / 2 + wall), (1, 0, 0), "rim of the shroud")},
        dims={"section_mm": ((XT60_W + 2 * wall, XT60_H + 2 * wall), "[measure]"),
              "contact_pitch_mm": (XT60_PITCH, "[measure]")},
        detail=detail, body_leaves=["plastic_yellow"])


# JST PH: housing PHR-2 is 5.8 x 4.5 (catalog); header B2B-PH-K 5.9 x 4.5 x 6.0
PH_PITCH = 2.0


def jst_ph2(detail="full", kind="pair", lead_mm=20.0):
    """JST PH 2.0 two-way. kind="pair": top-entry header B2B-PH-K on a board (z = 0 on the board top,
    pins in y = +-1.0) with the PHR-2 plug pushed in and its wires going up.
    kind="plug": the plug alone in the cable-connector frame (mates towards +x)."""
    b = Bag()
    if kind == "pair":
        hl, hw, hh = 5.9, 4.5, 6.0
        b.add("plastic_ivory.header", cut(cbox(0, 0, 0, hw, hl, hh), cbox(0, 0, 1.4, hw - 1.2, hl - 1.2, hh)))
        b.add("plastic_ivory.plug", cbox(0, 0, 1.4, hw - 1.3, hl - 1.3, 7.0))      # [measure] seated height
        for y, f in ((-PH_PITCH / 2, "lead_black"), (PH_PITCH / 2, "lead_red")):
            b.add("gold", cbox(0.0, y, -3.4, 0.64, 0.64, 3.4))
            b.add(f, wire([(0.0, y, 8.4), (0.0, y, 8.4 + lead_mm)], 1.1))
        nominal, mate = (hw, hl, None), Point((0, 0, 8.4), (0, 0, 1), "wires leave here")
    else:
        pl, pw, ph = 5.8, 4.5, 6.0            # length along the row, width, depth along the mating axis
        b.add("plastic_ivory.plug", box(-ph, 0.0, -pl / 2, pl / 2, 0.0, pw))
        b.add("plastic_ivory.plug", box(-ph + 1.0, -1.0, -pl / 2 + 0.6, pl / 2 - 0.6, pw, pw + 0.6))  # latch ramp
        for y in (-PH_PITCH / 2, PH_PITCH / 2):
            b.add("lens", cbox(0.02, y, pw / 2 - 0.5, 0.04, 0.9, 1.0))
        _leads(b, -ph, [(PH_PITCH / 2, pw / 2), (-PH_PITCH / 2, pw / 2)], lead_mm, 1.1, ["lead_red", "lead_black"])
        nominal, mate = (None, pl, pw), Point((0, 0, pw / 2), (1, 0, 0), "mating face")
    subs = check_leaves(b.subs())
    return Part(
        key="jst_ph2", title=f"JST PH 2.0, 2 pins ({kind})", prefix="ref_",
        frame="pair: z = 0 on the board top, the header centred on the origin, pins along y at +-1.0; "
              "plug: cable-connector frame (mating face at x = 0, mates towards +x, wires at -x, underside at z = 0)",
        subs=subs, nominal=nominal, nominal_src="jst_ph", mass_g=0.5, mass_src="[measure]",
        points={"wires" if kind == "pair" else "mate": mate},
        dims={"pitch_mm": (PH_PITCH, "jst_ph"), "plug_mm": ((5.8, 4.5), "jst_ph"), "header_mm": ((5.9, 4.5, 6.0), "jst_ph")},
        detail=detail, body_leaves=[k for k, _ in subs if k.startswith("plastic_ivory")])


def molex_mx125(detail="full", lead_mm=20.0):
    """Molex PicoBlade 1.25 mm 2-way plug (51021-0200, sold as "MX1.25"), cable-connector frame."""
    b = Bag()
    pl, pw, ph = 4.25, 3.2, 3.95         # RS listing; ph (along the mating axis) [measure]
    b.add("plastic_ivory.plug", box(-ph, 0.0, -pl / 2, pl / 2, 0.0, pw))
    b.add("plastic_ivory.plug", box(-ph + 0.6, -0.6, -pl / 2 + 0.4, pl / 2 - 0.4, pw, pw + 0.4))
    for y in (-0.625, 0.625):
        b.add("lens", cbox(0.02, y, pw / 2, 0.04, 0.7, 0.8))
    _leads(b, -ph, [(0.625, pw / 2), (-0.625, pw / 2)], lead_mm, 0.8, ["lead_red", "lead_black"])
    subs = check_leaves(b.subs())
    return Part(
        key="molex_mx125", title="Molex PicoBlade 1.25 mm (MX1.25), 2 pins", prefix="ref_",
        frame="cable-connector frame: mating face at x = 0, mates towards +x, wires at -x, underside at z = 0",
        subs=subs, nominal=(ph, pl, pw), nominal_src="molex_mx125", mass_g=0.2, mass_src="[measure]",
        points={"mate": Point((0, 0, pw / 2), (1, 0, 0))},
        dims={"pitch_mm": (1.25, "molex_mx125"), "housing_mm": ((pl, pw), "molex_mx125")},
        detail=detail, body_leaves=["plastic_ivory.plug"])


def rocker_switch(detail="full"):
    """KCD1-class snap-in rocker switch, two spade terminals. z = 0 on the panel's outer face: the
    bezel and rocker above, the body and terminals below; x along the long side, ON (I) at +x."""
    b = Bag()
    bx, by, bt = 21.0, 15.0, 2.0          # bezel ~21.2 x 15.0 (LCSC guide) [measure]
    cx, cy, depth = 19.0, 13.0, 12.0      # [measure] body that goes through the cut-out
    ox, oy = 15.0, 10.1                   # [measure] opening in the bezel for the rocker
    b.add("plastic_black", cut(cbox(0, 0, 0, bx, by, bt), cbox(0, 0, -0.1, ox, oy, bt + 0.2)))
    b.add("plastic_black.body", cbox(0, 0, -depth, cx, cy, depth))
    for sy in (1, -1):                    # snap clips on the long sides
        b.add("plastic_black.clip", cbox(0, sy * (cy / 2 + 0.4), -6.0, 8.0, 0.8, 4.0))
    rocker = box(-7.0, 7.0, -4.75, 4.75, 0.0, 3.0).rotate(cq.Vector(0, 0, 0), cq.Vector(0, 1, 0), -8)
    b.add("plastic_black.rocker", rocker.translate(cq.Vector(0, 0, 1.03)))    # lowest corner just above the body
    if detail == "full":
        b.add("label", cbox(4.5, 0.0, 4.73, 0.8, 3.0, 0.03))      # the I mark
        for x in (-4.0, 4.0):
            b.add("steel", cbox(x, 0, -depth - 7.0, 0.8, 4.8, 7.0))   # 4.8 mm spade terminals
    subs = check_leaves(b.subs(["plastic_black"]))
    return Part(
        key="rocker_switch", title="Rocker switch, KCD1 class", prefix="ref_",
        frame="z = 0 on the panel's outer face; bezel and rocker above, body below; x along the long side",
        subs=subs, nominal=(bx, by, None), nominal_src="rocker", mass_g=6.0, mass_src="[measure]",
        points={"cutout": Point((0, 0, 0), (0, 0, -1), f"panel cut-out about {cx} x {cy} mm [measure]")},
        dims={"bezel_mm": ((bx, by), "rocker [measure]"), "cutout_mm": ((cx, cy), "[measure]"), "depth_mm": (depth, "[measure]")},
        detail=detail, body_leaves=["plastic_black"])

