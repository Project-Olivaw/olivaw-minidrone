# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""LiPo packs: 1S with a JST PH lead, 2S 1200 mAh, 3S 2200 mAh and 3S 3300 mAh with XT60 and a JST XH
balance lead.

Frame: origin at the centre of the pack's underside, z = 0 there, x along the length; the leads
leave the +x end face and run straight along +x (a project bends them where its CAD needs). The
pack's own outline is `nominal`; `body_envelope` leaves the leads out. Sources: SOURCES.md, "Batteries".
"""

from .bits import Bag
from .connectors import XT60_H, XT60_PITCH, jst_ph2, xt60_female
from .core import Part, Point, check_leaves, loc
from .geom import box, cbox, soft, wire

XH_PITCH = 2.5                      # JST XH
XH_DEPTH, XH_HIGH = 7.0, 5.8        # [measure] housing depth along the lead, height
SM_PITCH = 2.5                      # JST SM (the "SM3P" plug of small 2S packs)
SM_BODY = (12.0, 9.6, 6.6)          # [measure] SMP-03V housing: length along the lead, width, height


def _put(b, part, L):
    """Add a connector part's sub-components to the bag, moved by the cq.Location L."""
    for leaf, s in part.subs:
        b.add(leaf, s.moved(L))


def _pack_body(b, L, W, H, wrap, label):
    r = min(H / 3.0, 4.0)
    b.add(wrap, soft(box(-L / 2, L / 2, -W / 2, W / 2, 0, H), r, "|X"))
    b.add(f"{label}.label", cbox(-L * 0.05, 0.0, H, L * 0.62, W - 2 * r - 1.0, 0.05))
    # the cell tabs under a band of shrink at the lead end
    b.add("plastic_black.endcap", soft(box(L / 2, L / 2 + 2.0, -W / 2 + 1.0, W / 2 - 1.0, 1.0, H - 1.0), 0.8, "|X"))


def lipo_pack(key, title, L, W, H, cells, mass_g, src, wrap="wrap_black", label="wrap_blue",
              lead_mm=40.0, balance_mm=60.0, detail="full", plug="xt60"):
    """A hard-wrapped soft pack with an XT60 female on 12 AWG leads and a JST XH balance lead, or
    (plug="sm3p") one three-wire lead to a JST SM 3-pin plug that carries power and balance."""
    b = Bag()
    _pack_body(b, L, W, H, wrap, label)
    x0 = L / 2 + 2.0
    zl = min(H * 0.62, H - 3.0)
    if plug == "sm3p":
        return _sm3p_pack(b, key, title, L, W, H, cells, mass_g, src, wrap, lead_mm, x0, zl, detail)
    for y, f in ((XT60_PITCH / 2, "lead_red"), (-XT60_PITCH / 2, "lead_black")):
        b.add(f, wire([(x0, y, zl), (x0 + lead_mm, y, zl)], 3.4))
    xt = xt60_female(detail=detail, lead_mm=0.0)
    _put(b, xt, loc(x0 + lead_mm + 16.0, 0.0, zl - XT60_H / 2))
    # balance lead: cells + 1 thin wires, side by side, to an XH plug
    n = cells + 1
    yb = -W / 2 + 2.0 + (n - 1) * XH_PITCH / 2 + 1.0
    zb = max(H * 0.28, 2.0)
    fins = ["wire_black"] + ["wire_red"] * (n - 1)
    for i in range(n):
        y = yb - (n - 1) * XH_PITCH / 2 + i * XH_PITCH
        b.add(fins[i], wire([(x0, y, zb), (x0 + balance_mm, y, zb)], 1.3))
    hl = (n - 1) * XH_PITCH + 4.9
    b.add("plastic_white.xh", box(x0 + balance_mm, x0 + balance_mm + XH_DEPTH, yb - hl / 2, yb + hl / 2,
                                  zb - XH_HIGH / 2, zb + XH_HIGH / 2))
    subs = check_leaves(b.subs([wrap]))
    return Part(
        key=key, title=title, prefix="bat_",
        frame="origin at the centre of the underside; x along the length; leads leave the +x end and run "
              "along +x: power leads (red at +y) to an XT60 female, the balance lead at -y to a JST XH plug",
        subs=subs, nominal=(L, W, H), nominal_src=src, mass_g=mass_g, mass_src=src,
        points={"xt60": Point((x0 + lead_mm + 16.0, 0.0, zl), (1, 0, 0), "mating face of the XT60"),
                "lead_exit": Point((L / 2, 0.0, zl), (1, 0, 0))},
        dims={"pack_mm": ((L, W, H), src), "cells": (cells, src), "lead_mm": (lead_mm, "[measure] drawn length")},
        detail=detail, body_leaves=[wrap])


def _sm3p_pack(b, key, title, L, W, H, cells, mass_g, src, wrap, lead_mm, x0, zl, detail):
    ln, wd, ht = SM_BODY
    for i, f in enumerate(("wire_black", "wire_white", "wire_red")):      # B-, mid, B+ [measure] colours
        y = (i - 1) * SM_PITCH
        b.add(f, wire([(x0, y, zl), (x0 + lead_mm, y, zl)], 1.4))
    b.add("plastic_white.sm", box(x0 + lead_mm, x0 + lead_mm + ln, -wd / 2, wd / 2, zl - ht / 2, zl + ht / 2))
    for i in range(3):
        b.add("lens", box(x0 + lead_mm + ln, x0 + lead_mm + ln + 0.04, (i - 1) * SM_PITCH - 0.7,
                          (i - 1) * SM_PITCH + 0.7, zl - 1.0, zl + 1.0))
    subs = check_leaves(b.subs([wrap]))
    return Part(
        key=key, title=title, prefix="bat_",
        frame="origin at the centre of the underside; x along the length; one three-wire lead leaves the +x "
              "end along +x to a JST SM 3-pin plug (power and balance in one)",
        subs=subs, nominal=(L, W, H), nominal_src=src, mass_g=mass_g, mass_src=src + " [measure]",
        points={"plug": Point((x0 + lead_mm + ln, 0.0, zl), (1, 0, 0), "mating face of the SM plug"),
                "lead_exit": Point((L / 2, 0.0, zl), (1, 0, 0))},
        dims={"pack_mm": ((L, W, H), src + " [measure]"), "cells": (cells, "hardware pool"),
              "sm_pitch_mm": (SM_PITCH, "jst_sm"), "sm_body_mm": (SM_BODY, "[measure]")},
        detail=detail, body_leaves=[wrap])


def lipo_3s_2200(detail="full", lead_mm=40.0):
    return lipo_pack("lipo_3s_2200", "LiPo 3S 2200 mAh, XT60 (OVONIC)", 105.0, 33.0, 21.0, 3, 168.0,
                     "lipo_3s_2200", lead_mm=lead_mm, detail=detail)


def lipo_3s_3300(detail="full", lead_mm=40.0):
    return lipo_pack("lipo_3s_3300", "LiPo 3S 3300 mAh, XT60", 137.0, 43.0, 22.0, 3, 297.0, "lipo_3s_3300",
                     wrap="wrap_grey", label="wrap_black", lead_mm=lead_mm, detail=detail)


def lipo_2s_1200(detail="full", lead_mm=40.0, size=(72.0, 35.0, 17.0), mass_g=88.0, plug="sm3p"):
    """2S 1200 mAh 10C pack; the owned ones have a JST SM 3-pin plug (hardware pool). They were never
    measured: the default size is a cited soft pack of similar capacity, pass `size` once measured."""
    L, W, H = size
    name = "JST SM 3-pin" if plug == "sm3p" else "XT60"
    return lipo_pack("lipo_2s_1200", f"LiPo 2S 1200 mAh, {name}", L, W, H, 2, mass_g, "lipo_2s_1200",
                     wrap="wrap_blue", label="wrap_black", lead_mm=lead_mm, detail=detail, plug=plug)


def lipo_1s_ph(detail="full", size=(40.0, 25.0, 9.0), mass_g=20.0, lead_mm=45.0):
    """1S pouch cell with its protection board under orange tape and a JST PH 2.0 plug."""
    L, W, H = size
    b = Bag()
    r = min(H / 3.0, 2.0)
    b.add("shield.pouch", soft(box(-L / 2, L / 2 - 4.0, -W / 2, W / 2, 0, H), r, "|X"))
    b.add("wrap_orange.pcm", soft(box(L / 2 - 4.0, L / 2, -W / 2 + 0.5, W / 2 - 0.5, 0.8, H - 0.8), 0.6, "|X"))
    b.add("label", cbox(-4.0, 0.0, H, L * 0.55, W * 0.6, 0.04))
    zl = H / 2
    for y, f in ((1.0, "lead_red"), (-1.0, "lead_black")):
        b.add(f, wire([(L / 2 - 0.5, y, zl), (L / 2 + lead_mm, y, zl)], 1.1))
    plug = jst_ph2(kind="plug", lead_mm=0.0)
    for leaf, s in plug.subs:
        b.add(leaf, s.moved(loc(L / 2 + lead_mm + 6.0, 0.0, zl - 2.25)))
    subs = check_leaves(b.subs(["shield.pouch"]))
    return Part(
        key="lipo_1s_ph", title="LiPo 1S pouch cell, JST PH 2.0 lead", prefix="bat_",
        frame="origin at the centre of the underside; x along the length; the protection board and the "
              "red/black lead at +x, the PH plug mating towards +x",
        subs=subs, nominal=(L, W, H), nominal_src="lipo_1s_ph", mass_g=mass_g, mass_src="lipo_1s_ph [measure]",
        points={"plug": Point((L / 2 + lead_mm + 6.0, 0.0, zl), (1, 0, 0), "PH plug mating face")},
        dims={"cell_mm": ((L, W, H), "lipo_1s_ph [measure]")},
        detail=detail, body_leaves=["shield.pouch", "wrap_orange.pcm"])


