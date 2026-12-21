# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Small hardware: 623ZZ and 627ZZ shielded ball bearings and the M3 brass heat-set insert.

Bearing frame: axis along z, z = 0 on one face, the bearing in z 0..width, centred on the origin.
Insert frame: axis along z, z = 0 on the top face (flush with the printed surface once pressed in),
the insert in z -length..0. Sources: SOURCES.md, section "Hardware".
"""
from .bits import Bag
from .core import Hole, Part, Point, check_leaves
from .geom import lathe

BEARINGS = {               # bore, outside diameter, width: ISO 15 boundary dimensions, series 62/60
    "623zz": (3.0, 10.0, 4.0, 1.6),       # last value: mass in g [measure] typical
    "627zz": (7.0, 22.0, 7.0, 13.0),
}


def _bearing(key, detail):
    d, D, B, mass = BEARINGS[key]
    b = Bag()
    t = max(0.3, (D - d) * 0.09)                         # ring wall [measure]
    ch = min(0.3, t / 3)
    ro, ri = D / 2, d / 2
    b.add("steel.outer", lathe([(ro - t, 0), (ro - ch, 0), (ro, ch), (ro, B - ch), (ro - ch, B), (ro - t, B)]))
    b.add("steel.inner", lathe([(ri, ch), (ri + ch, 0), (ri + t, 0), (ri + t, B), (ri + ch, B), (ri, B - ch)]))
    recess = min(0.25, B * 0.06)
    b.add("steel_dark.shields", lathe([(ri + t + 0.1, recess), (ro - t - 0.1, recess), (ro - t - 0.1, B - recess),
                                       (ri + t + 0.1, B - recess)]))
    if detail == "full":                                 # the shield's lock ring, a fine line at the outer edge
        for z0, z1 in ((recess - 0.02, recess), (B - recess, B - recess + 0.02)):
            b.add("steel.lockring", lathe([(ro - t - 0.6, z0), (ro - t - 0.1, z0), (ro - t - 0.1, z1), (ro - t - 0.6, z1)]))
    subs = check_leaves(b.subs(["steel.outer"]))
    name = key.upper()
    return Part(
        key=f"bearing_{key}", title=f"Ball bearing {name} ({d:g} x {D:g} x {B:g} mm)", prefix="brg_",
        frame="axis along z; z = 0 on one face, the bearing in z 0..width; centred on the origin",
        subs=subs, nominal=(D, D, B), nominal_src="iso15", mass_g=mass, mass_src="[measure] typical",
        holes=[Hole(0, 0, B, d, (0, 0, -1), f"bore {d:g} mm")],
        points={"axis": Point((0, 0, B / 2), (0, 0, 1), "centre of the bearing")},
        dims={"bore_mm": (d, "iso15"), "outside_mm": (D, "iso15"), "width_mm": (B, "iso15")},
        detail=detail, body_leaves=["steel.outer", "steel.inner", "steel_dark.shields"])


def bearing_623zz(detail="full"):
    return _bearing("623zz", detail)


def bearing_627zz(detail="full"):
    return _bearing("627zz", detail)


def m3_insert(detail="full", od=4.6, length=5.7, hole=4.0):
    """M3 brass heat-set insert: two knurled bands, a smooth lead-in at the bottom, an M3 bore."""
    b = Bag()
    ro, rb, rr = od / 2, 1.25, od / 2 - 0.35           # outside, bore (M3 minor), groove root [measure]
    L = length
    # outline in (r, z), up the outside then back down the bore: lead-in, knurled band, groove, band
    prof = [(rb, -L), (rr - 0.15, -L), (rr - 0.15, -L + 0.8), (ro, -L + 0.9)]
    if detail == "full":
        prof += [(ro, -L + 2.5), (rr, -L + 2.6), (rr, -L + 3.0), (ro, -L + 3.1)]
    prof += [(ro, 0.0), (rb + 0.25, 0.0), (rb, -0.25)]
    bands = [(-L + 0.9, -L + 2.5), (-L + 3.1, 0.0)] if detail == "full" else []
    b.add("brass", lathe(prof))
    if bands:                                            # knurl ridges seen as fine rings
        for z0, z1 in bands:
            n = int((z1 - z0) / 0.55)
            for i in range(1, n):
                z = z0 + i * (z1 - z0) / n
                b.add("brass.knurl", lathe([(ro, z - 0.06), (ro + 0.05, z - 0.06), (ro + 0.05, z + 0.06), (ro, z + 0.06)]))
    subs = check_leaves(b.subs(["brass"]))
    return Part(
        key="m3_insert", title=f"M3 heat-set insert ({od:g} x {length:g} mm)", prefix="ins_",
        frame="axis along z; z = 0 on the top face (flush with the printed surface); the insert in z -length..0",
        subs=subs, nominal=(od, od, length), nominal_src="m3_insert", mass_g=0.3, mass_src="[measure]",
        holes=[Hole(0, 0, 0, 3.0, (0, 0, -1), "M3 thread")],
        points={"seat": Point((0, 0, 0), (0, 0, 1), f"print a {hole:g} mm hole, 6.5 deep [measure]")},
        dims={"od_mm": (od, "m3_insert [measure]"), "length_mm": (length, "m3_insert [measure]"),
              "hole_mm": (hole, "m3_insert [measure]")},
        detail=detail, body_leaves=["brass"])
