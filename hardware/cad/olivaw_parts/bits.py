# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Small things that sit on boards: connectors, buttons, chips, passives, headers, mounting holes.
Each helper returns {leaf: [shapes]} so a board can merge them by finish (one component per finish
keeps the STEP file and the manual fast). Sizes are typical packages; see SOURCES.md, "Packages"."""
from collections import defaultdict

from .geom import box, cbox, cylz, header_body, lathe, pin_row, rbox

# packages (body length, width, height) [measure]: typical values, see SOURCES.md
SOT223 = (6.5, 3.5, 1.6)
SOIC16 = (10.0, 3.9, 1.6)
SOP16W = (10.0, 6.0, 1.7)     # CH340C class, wide SOP
QFN5 = (5.0, 5.0, 0.9)
R0603 = (1.6, 0.8, 0.5)
R1206 = (3.2, 1.6, 0.6)
LED0603 = (1.6, 0.8, 0.6)
HEADER_BODY_H = 2.54           # plastic of a 2.54 mm male header
PIN_W = 0.64                   # square post


class Bag:
    """Collects shapes by leaf name."""

    def __init__(self):
        self.d = defaultdict(list)

    def add(self, leaf, *shapes):
        for s in shapes:
            if isinstance(s, (list, tuple)):
                self.d[leaf].extend(s)
            else:
                self.d[leaf].append(s)
        return self

    def merge(self, other):
        for k, v in other.d.items():
            self.d[k].extend(v)
        return self

    def subs(self, order=None):
        from .geom import many
        keys = list(self.d)
        if order:
            keys = [k for k in order if k in self.d] + [k for k in keys if k not in order]
        return [(k, many(self.d[k])) for k in keys if self.d[k]]


def pcb(lx, ly, t=1.6, r=0.6, cx=0.0, cy=0.0):
    """Board outline centred on (cx, cy), underside at z = 0. Holes are drawn as rings on top."""
    return rbox(cx - lx / 2, cx + lx / 2, cy - ly / 2, cy + ly / 2, 0, t, r)


def hole_ring(x, y, z, d, ring=1.0):
    """A plated mounting hole seen from above: a thin metal annulus standing 0.03 mm proud,
    and a dark disc for the hole itself (no boolean through the board)."""
    od = d + 2 * ring
    return {"gold": [lathe([(d / 2, 0), (od / 2, 0), (od / 2, 0.03), (d / 2, 0.03)], (x, y, z))],
            "lens": [cylz(x, y, z, z + 0.035, d)]}


def chip(b, x, y, z, pkg, leads="two", rot=False):
    """IC body with gull-wing leads on two sides (or four, or none for QFN)."""
    lx, ly, h = pkg
    if rot:
        lx, ly = ly, lx
    b.add("chip", cbox(x, y, z, lx, ly, h))
    if leads == "none":
        return
    pitch, w = 1.27, 0.4
    sides = ("y",) if leads == "two" else ("x", "y")
    for side in sides:
        if side == "y":
            n = max(2, int(lx / pitch))
            x0 = x - (n - 1) * pitch / 2
            for sy in (-1, 1):
                for i in range(n):
                    b.add("gold", cbox(x0 + i * pitch, y + sy * (ly / 2 + 0.35), z, w, 0.7, 0.25))
        else:
            n = max(2, int(ly / pitch))
            y0 = y - (n - 1) * pitch / 2
            for sx in (-1, 1):
                for i in range(n):
                    b.add("gold", cbox(x + sx * (lx / 2 + 0.35), y0 + i * pitch, z, 0.7, w, 0.25))


def sot223(b, x, y, z, rot=False):
    """Regulator (AMS1117 class): body, three leads one side, a wide tab the other."""
    lx, ly, h = SOT223
    if rot:
        b.add("chip", cbox(x, y, z, ly, lx, h))
        b.add("gold", cbox(x - ly / 2 - 0.9, y, z, 1.8, 3.0, 0.25))
        for i in (-1, 0, 1):
            b.add("gold", cbox(x + ly / 2 + 0.8, y + i * 2.3, z, 1.6, 0.7, 0.25))
        return
    b.add("chip", cbox(x, y, z, lx, ly, h))
    b.add("gold", cbox(x, y + ly / 2 + 0.9, z, 3.0, 1.8, 0.25))
    for i in (-1, 0, 1):
        b.add("gold", cbox(x + i * 2.3, y - ly / 2 - 0.8, z, 0.7, 1.6, 0.25))


def passive(b, x, y, z, pkg=R0603, rot=False, leaf="smd"):
    lx, ly, h = pkg
    if rot:
        lx, ly = ly, lx
    b.add(leaf, cbox(x, y, z, lx, ly, h))


def passives(b, pts, z, pkg=R0603):
    for p in pts:
        passive(b, p[0], p[1], z, pkg, rot=len(p) > 2 and p[2])


def led(b, x, y, z, rot=False):
    passive(b, x, y, z, LED0603, rot, leaf="led")


def tact(b, x, y, z, size=(4.0, 3.0, 1.6), cap=(1.6, 1.0, 0.5)):
    """SMD push button: metal body, dark actuator on top."""
    lx, ly, h = size
    b.add("shield", cbox(x, y, z, lx, ly, h))
    b.add("plastic_black", cbox(x, y, z + h, cap[0], cap[1], cap[2]))


def usb_micro(b, x_mouth, y, z, outward=-1):
    """Micro-B receptacle, mouth at x_mouth facing `outward` (+1 or -1 along x).
    Body 7.5 wide, 5.0 deep, 2.5 high [measure]."""
    w, d, h = 7.5, 5.0, 2.5
    x0, x1 = sorted((x_mouth, x_mouth - outward * d))
    b.add("shield", box(x0, x1, y - w / 2, y + w / 2, z, z + h))
    xm = x_mouth + outward * 0.04
    b.add("lens", box(min(xm, x_mouth), max(xm, x_mouth), y - 3.0, y + 3.0, z + 0.6, z + 1.9))


def usb_c(b, x_mouth, y, z, outward=-1):
    """USB-C receptacle, mouth at x_mouth facing `outward`. Body 8.94 x 7.35 x 3.16 (mid-mount
    receptacles vary; [measure]); opening 8.34 x 2.56 from the USB Type-C specification."""
    w, d, h = 8.94, 7.35, 3.16
    x0, x1 = sorted((x_mouth, x_mouth - outward * d))
    b.add("shield", _stadium_x(x0, x1, y, z + h / 2, w, h))
    xm = x_mouth + outward * 0.04
    b.add("lens", _stadium_x(min(xm, x_mouth), max(xm, x_mouth), y, z + h / 2, 8.34 - 0.6, 2.56 - 0.3))


def _stadium_x(x0, x1, y, zc, w, h):
    """A rounded slot shape (stadium) extruded along x: the USB-C outline."""
    import cadquery as cq
    wp = cq.Workplane("YZ").workplane(offset=x0).center(y, zc).slot2D(w, h, 0).extrude(x1 - x0)
    return wp.val()


def male_header(b, x0, y, n, z_board_top, z_board_bottom, down=True, rows=1, axis="x", tail=1.0,
                mate=6.0):
    """2.54 mm male header soldered through a board. down=True: plastic under the board and the
    pins pointing down (a board that plugs into a socket); else plastic and pins on top."""
    if down:
        zb0 = z_board_bottom - HEADER_BODY_H
        b.add("plastic_black.header", header_body(x0, y, n, z0=zb0, h=HEADER_BODY_H, rows=rows, axis=axis))
        z0, z1 = zb0 - mate, z_board_top + tail
    else:
        b.add("plastic_black.header", header_body(x0, y, n, z0=z_board_top, h=HEADER_BODY_H, rows=rows, axis=axis))
        z0, z1 = z_board_bottom - tail, z_board_top + HEADER_BODY_H + mate
    for r in range(rows):
        if axis == "x":
            b.add("gold", pin_row(x0, y + r * 2.54, n, z0=z0, z1=z1, w=PIN_W))
        else:
            b.add("gold", pin_row(x0 + r * 2.54, y, n, z0=z0, z1=z1, w=PIN_W, axis="y"))


def pads(b, x0, y, n, z, pitch=2.54, axis="x", d=1.0, ring=0.45):
    """Plated through-holes with no header in them (a row of gold rings)."""
    for i in range(n):
        x, yy = (x0 + i * pitch, y) if axis == "x" else (x0, y + i * pitch)
        for k, v in hole_ring(x, yy, z, d, ring).items():
            b.add(k, v)


def screw_terminal(b, x, y, z, n, pitch=5.0, depth=7.6, h=10.0, leaf="plastic_blue", facing="-x"):
    """PCB screw terminal block of n ways centred on (x, y), wire entries facing `facing`
    ("+x", "-x", "+y" or "-y"); the screws are on top."""
    from .geom import rot, move
    t = Bag()
    w = n * pitch
    t.add(leaf, cbox(0.0, 0.0, z, depth, w, h * 0.62))
    t.add(leaf, cbox(-0.8, 0.0, z + h * 0.62, depth - 1.6, w, h * 0.38))
    y0 = -(n - 1) * pitch / 2
    for i in range(n):
        yy = y0 + i * pitch
        t.add("steel", cylz(-0.8, yy, z + h, z + h + 0.3, min(3.2, pitch - 0.4)))       # screw head
        t.add("lens", cbox(-0.8, yy, z + h + 0.3, 0.5, min(2.6, pitch - 1.0), 0.03))    # slot
        t.add("lens", cbox(depth / 2 + 0.025, yy, z + 1.2, 0.04, pitch - 1.6, 3.2))     # wire entry
    deg = {"+x": 0, "+y": 90, "-x": 180, "-y": 270}[facing]
    for k, shapes in t.d.items():
        b.add(k, [move(rot(s_, "z", deg), x, y) for s_ in shapes])
