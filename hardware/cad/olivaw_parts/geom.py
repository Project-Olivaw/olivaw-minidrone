# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Shapes the part models are built from. Plain solids, extrusions and revolutions: few booleans,
so the meshes the manual draws come out clean (docs/lessons.md: booleans broke the bearings once).
All lengths in mm."""
import math

import cadquery as cq

V = cq.Vector


def box(x0, x1, y0, y1, z0, z1):
    return cq.Solid.makeBox(x1 - x0, y1 - y0, z1 - z0, V(x0, y0, z0))


def cbox(cx, cy, z0, lx, ly, h):
    """Box centred on (cx, cy), from z0 up by h."""
    return box(cx - lx / 2, cx + lx / 2, cy - ly / 2, cy + ly / 2, z0, z0 + h)


def rbox(x0, x1, y0, y1, z0, z1, r):
    """Box with its vertical edges rounded by r."""
    r = min(r, (x1 - x0) / 2 - 0.01, (y1 - y0) / 2 - 0.01)
    w = (cq.Workplane("XY").workplane(offset=z0).center((x0 + x1) / 2, (y0 + y1) / 2)
         .rect(x1 - x0, y1 - y0).extrude(z1 - z0))
    return w.edges("|Z").fillet(r).val() if r > 0 else w.val()


def soft(solid, r, sel=None):
    """Round edges of a solid (all of them, or those a CadQuery selector picks)."""
    w = cq.Workplane(obj=solid)
    w = w.edges(sel) if sel else w.edges()
    return w.fillet(r).val()


def cyl(p, axis, d, length):
    """Cylinder from point p along the unit vector `axis`."""
    return cq.Solid.makeCylinder(d / 2, length, V(*p), V(*axis))


def cylz(x, y, z0, z1, d):
    return cq.Solid.makeCylinder(d / 2, z1 - z0, V(x, y, z0), V(0, 0, 1))


def lathe(profile, origin=(0, 0, 0), axis=(0, 0, 1)):
    """Solid of revolution. `profile` is a closed list of (r, h) points in the half plane r >= 0;
    it is turned about `axis` through `origin`, h measured along the axis."""
    w = cq.Workplane("XZ").polyline(profile).close().revolve(360, (0, 0, 0), (0, 1, 0))
    s = w.val()
    return place(s, origin, axis)


def tube(p, axis, od, idia, length):
    """Hollow cylinder made by revolution (no boolean)."""
    ro, ri = od / 2, idia / 2
    return lathe([(ri, 0), (ro, 0), (ro, length), (ri, length)], p, axis)


def place(s, origin=(0, 0, 0), axis=(0, 0, 1)):
    """Move a solid built around +z at the origin so +z becomes `axis` and the origin `origin`."""
    a = V(*axis).normalized()
    z = V(0, 0, 1)
    if (a - z).Length > 1e-9:
        if (a + z).Length < 1e-9:
            s = s.rotate(V(0, 0, 0), V(1, 0, 0), 180)
        else:
            n = z.cross(a)
            ang = math.degrees(math.acos(max(-1.0, min(1.0, z.dot(a)))))
            s = s.rotate(V(0, 0, 0), n, ang)
    return s.translate(V(*origin))


def prism(points, z0, h, plane="XY"):
    """Polygon in a plane extruded by h; z0 is the offset along the plane normal."""
    return cq.Workplane(plane).workplane(offset=z0).polyline(points).close().extrude(h).val()


def rot(s, axis, deg, about=(0, 0, 0)):
    ax = {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}[axis]
    return s.rotate(V(*about), V(*about) + V(*ax), deg)


def move(s, x=0.0, y=0.0, z=0.0):
    return s.translate(V(x, y, z))


def many(shapes):
    """One compound from several solids, so they export as a single component."""
    flat = [s for s in shapes if s is not None]
    return flat[0] if len(flat) == 1 else cq.Compound.makeCompound(flat)


def fuse(first, *rest):
    out = first
    for s in rest:
        out = out.fuse(s)
    return out.clean()


def cut(first, *rest):
    out = first
    for s in rest:
        out = out.cut(s)
    return out.clean()


def pin_row(x0, y, n, pitch=2.54, z0=-3.0, z1=8.5, w=0.64, axis="x"):
    """Square pins in a row: n pins starting at (x0, y) going +x (or +y), from z0 to z1."""
    out = []
    for i in range(n):
        x, yy = (x0 + i * pitch, y) if axis == "x" else (x0, y + i * pitch)
        out.append(cbox(x, yy, z0, w, w, z1 - z0))
    return out


def header_body(x0, y, n, pitch=2.54, z0=0.0, h=2.5, rows=1, axis="x"):
    """Black plastic strip of a male header: n pins from (x0, y), `rows` rows deep."""
    length, depth = n * pitch, rows * pitch
    xc = x0 + (n - 1) * pitch / 2
    yc = y + (rows - 1) * pitch / 2
    if axis == "x":
        return cbox(xc, yc, z0, length, depth, h)
    xc, yc = x0 + (rows - 1) * pitch / 2, y + (n - 1) * pitch / 2
    return cbox(xc, yc, z0, depth, length, h)


def ring_holes(cx, cy, z0, z1, d, n, r, start=0.0):
    """n small cylinders on a circle: screw heads, bolt circles."""
    out = []
    for i in range(n):
        a = math.radians(start + i * 360 / n)
        out.append(cylz(cx + r * math.cos(a), cy + r * math.sin(a), z0, z1, d))
    return out


def fins(x0, x1, y0, y1, z0, z1, n, t, along="x"):
    """n parallel fins of thickness t, spread across the box (fins run along `along`)."""
    out = []
    if along == "x":
        step = (y1 - y0 - t) / (n - 1)
        for i in range(n):
            out.append(box(x0, x1, y0 + i * step, y0 + i * step + t, z0, z1))
    else:
        step = (x1 - x0 - t) / (n - 1)
        for i in range(n):
            out.append(box(x0 + i * step, x0 + i * step + t, y0, y1, z0, z1))
    return out


def wire(points, d):
    """A round wire along a polyline (straight segments with ball joints)."""
    out = []
    for a, b in zip(points[:-1], points[1:]):
        va, vb = V(*a), V(*b)
        ln = (vb - va).Length
        if ln > 1e-6:
            out.append(cq.Solid.makeCylinder(d / 2, ln, va, (vb - va).normalized()))
    for p in points[1:-1]:
        out.append(cq.Solid.makeSphere(d / 2, V(*p), angleDegrees1=-90, angleDegrees2=90))
    return many(out)
