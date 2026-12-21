# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""NVIDIA Jetson Nano developer kit (B01): carrier board, module and heat sink.

Frame: z = 0 on the underside of the carrier board (its feet below are not drawn), centred on the board;
x along the 100 mm side; the I/O edge (power, USB, HDMI and DP, Ethernet) faces -y; the module and
its finned heat sink sit over the +y half; the 40-pin header J41 runs along the +y edge.
Port positions along the edge are [measure]. Sources: SOURCES.md, section "Compute".
"""
from .bits import Bag, hole_ring, male_header
from .core import Hole, Part, Point, check_leaves
from .geom import box, cbox, cylz, fins

J = dict(L=100.0, W=80.0, H=29.0, t=1.6, mod_l=70.0, mod_w=45.0, holes=(86.0, 58.0), sink_l=60.0, sink_w=40.0)


def _port(b, leaf, x, w, d, h, z, y_edge, proud=1.5, mouth=None):
    """A connector at the -y edge: width w along x, depth d into the board, height h, proud past the edge."""
    b.add(leaf, box(x - w / 2, x + w / 2, y_edge - proud, y_edge - proud + d, z, z + h))
    if mouth:
        mw, mh = mouth
        b.add("lens", box(x - mw / 2, x + mw / 2, y_edge - proud - 0.04, y_edge - proud, z + (h - mh) / 2, z + (h + mh) / 2))


def jetson_nano(detail="full"):
    j = J
    b = Bag()
    hl, hw, t = j["L"] / 2, j["W"] / 2, j["t"]
    b.add("mask_green", box(-hl, hl, -hw, hw, 0.0, t))
    hx, hy = j["holes"][0] / 2, j["holes"][1] / 2
    holes = [Hole(sx * hx, sy * hy + 4.0, t, 2.8, (0, 0, -1), "M2.5 [measure] pattern from a forum drawing")
             for sx in (1, -1) for sy in (1, -1)]
    for h in holes:
        for k, v in hole_ring(h.x, h.y, t, 2.8, 1.0).items():
            b.add(k, v)
    # I/O edge at -y: barrel jack, micro-USB, HDMI and DP stack, two USB 3.0 stacks, RJ45 [measure positions]
    ye = -hw
    _port(b, "plastic_black.jack", -42.0, 9.0, 14.0, 11.0, t, ye, mouth=(5.5, 5.5))
    _port(b, "shield.microusb", -33.5, 7.5, 5.0, 2.5, t, ye, proud=1.0, mouth=(6.8, 1.6))
    _port(b, "shield.hdmi_dp", -21.0, 16.0, 13.0, 13.0, t, ye, mouth=(14.0, 4.5))
    _port(b, "shield.usb_a", -2.5, 14.5, 17.0, 15.7, t, ye, mouth=(12.5, 5.0))
    _port(b, "shield.usb_b", 14.5, 14.5, 17.0, 15.7, t, ye, mouth=(12.5, 5.0))
    _port(b, "shield.rj45", 34.0, 16.0, 21.0, 13.5, t, ye, mouth=(11.5, 8.0))
    for x in (-2.5, 14.5):
        b.add("plastic_blue.usb3", box(x - 6.0, x + 6.0, ye - 1.5 - 0.03, ye - 1.5, t + 3.0, t + 4.6))
        b.add("plastic_blue.usb3", box(x - 6.0, x + 6.0, ye - 1.5 - 0.03, ye - 1.5, t + 10.8, t + 12.4))
    # module on its SO-DIMM socket, heat sink on top
    my = hw - 6.0 - j["mod_w"] / 2                     # leaves room for J41 along the +y edge
    b.add("plastic_black.sodimm", cbox(0.0, my - j["mod_w"] / 2 + 3.0, t, j["mod_l"], 6.0, 4.6))
    zm = t + 4.6
    b.add("mask_blue.module", box(-j["mod_l"] / 2, j["mod_l"] / 2, my - j["mod_w"] / 2, my + j["mod_w"] / 2, zm, zm + 1.0))
    zs = zm + 1.0
    sl, sw = j["sink_l"], j["sink_w"]
    base = 4.0
    b.add("alu_black.sink", box(-sl / 2, sl / 2, my - sw / 2, my + sw / 2, zs, zs + base))
    b.add("alu_black.fins", fins(-sl / 2, sl / 2, my - sw / 2, my + sw / 2, zs + base, j["H"], 13, 1.2, "x"))
    if detail == "full":
        for sx in (1, -1):
            for sy in (1, -1):                         # fan screw holes on the fin tops [measure]
                b.add("lens", cylz(sx * 26.0, my + sy * 15.0, j["H"], j["H"] + 0.02, 2.4))
        male_header(b, -24.13, hw - 3.6, 20, t, 0.0, down=False, rows=2)
        b.add("plastic_black.fan_hdr", cbox(39.5, 22.0, t, 8.0, 5.0, 6.0))        # J15 [measure]
        b.add("plastic_white.csi", cbox(-hl + 5.0, 0.0, t, 5.0, 22.0, 5.5))
        b.add("chip", cbox(0.0, -17.0, t, 10.0, 10.0, 1.2))
    subs = check_leaves(b.subs(["mask_green"]))
    return Part(
        key="jetson_nano", title="NVIDIA Jetson Nano developer kit (B01)", prefix="pcb_",
        frame=__doc__.split("\n\n")[1].replace("\n", " "),
        subs=subs, nominal=(j["L"], j["W"], j["H"]), nominal_src="jetson_nano", mass_g=250.0,
        mass_src="[measure] module, carrier and heat sink", holes=holes,
        points={"io_edge": Point((0, -hw, t), (0, -1, 0), "I/O edge"),
                "power": Point((-42.0, -hw - 1.5, t + 5.5), (0, -1, 0), "J25 barrel jack, 5.5/2.1 mm, 5 V 4 A with J48 fitted")},
        dims={"board_mm": ((j["L"], j["W"]), "jetson_nano"), "height_mm": (j["H"], "jetson_nano"),
              "module_mm": ((j["mod_l"], j["mod_w"]), "jetson_nano"), "holes_mm": (j["holes"], "[measure]"),
              "sink_mm": ((sl, sw), "[measure]")},
        detail=detail, body_leaves=["mask_green", "alu_black.sink", "alu_black.fins"])
