# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""The Part record every model returns, and the ways a project puts one into its assembly.

A part is built in its own local frame (written in `frame`), made of named sub-components whose
names are finishes from palette.py, and carries its key dimensions as data: `nominal` (the cited
outline), `holes`, `points` (shaft axes, connectors), `mass_g`. Numbers come from SOURCES.md; a
source that starts with "[measure]" was not confirmed and must be checked on the real part.
"""
from dataclasses import dataclass, field

import cadquery as cq

from .geom import box, many
from .palette import FINISHES, finish_of, rgb


@dataclass
class Hole:
    """A mounting hole or threaded hole: centre of its opening, diameter, axis into the part."""
    x: float
    y: float
    z: float
    dia: float
    axis: tuple = (0.0, 0.0, -1.0)
    note: str = ""


@dataclass
class Point:
    """A named datum: where something is and which way it faces (a shaft, a connector mouth)."""
    at: tuple
    dir: tuple = (0.0, 0.0, 1.0)
    note: str = ""


@dataclass
class Part:
    key: str                      # registry name, e.g. "esp32_devkit_v1"
    title: str                    # what it is, for the catalogue
    prefix: str                   # the makerkit name prefix a project should use: pcb_, ref_, bat_ ...
    frame: str                    # the local frame in words
    subs: list                    # [(leaf name, shape)]; leaf = finish or finish.detail
    nominal: tuple                # (lx, ly, lz) the cited outline, see `nominal_src`
    nominal_src: str
    mass_g: float
    mass_src: str
    holes: list = field(default_factory=list)
    points: dict = field(default_factory=dict)
    dims: dict = field(default_factory=dict)        # name -> (value, source)
    detail: str = "full"
    body_leaves: list = None      # the sub-components `nominal` describes (default: all of them)

    # ---- data
    @property
    def envelope(self):
        """(x0, x1, y0, y1, z0, z1) of the model as built, in the local frame."""
        bb = self.compound().BoundingBox()
        return (round(bb.xmin, 3), round(bb.xmax, 3), round(bb.ymin, 3), round(bb.ymax, 3),
                round(bb.zmin, 3), round(bb.zmax, 3))

    @property
    def body_envelope(self):
        """Envelope of the `body_leaves` only (a battery without its leads)."""
        if not self.body_leaves:
            return self.envelope
        bb = many([s for n, s in self.subs if n in self.body_leaves]).BoundingBox()
        return (round(bb.xmin, 3), round(bb.xmax, 3), round(bb.ymin, 3), round(bb.ymax, 3),
                round(bb.zmin, 3), round(bb.zmax, 3))

    @property
    def size(self):
        x0, x1, y0, y1, z0, z1 = self.envelope
        return (round(x1 - x0, 3), round(y1 - y0, 3), round(z1 - z0, 3))

    def leaves(self):
        return [n for n, _ in self.subs]

    # ---- geometry for a project
    def compound(self, loc=None):
        """All sub-components as one compound, moved by `loc` (a cq.Location) if given."""
        c = many([s for _, s in self.subs])
        if not isinstance(c, cq.Compound):
            c = cq.Compound.makeCompound([c])
        return c.moved(loc) if loc is not None else c

    def envelope_solid(self, loc=None):
        """The envelope as one box: use it where a project's interference check used the old box."""
        x0, x1, y0, y1, z0, z1 = self.envelope
        b = box(x0, x1, y0, y1, z0, z1)
        return b.moved(loc) if loc is not None else b

    def assembly(self, name, loc=None):
        """A cq.Assembly named `name` whose children are the sub-components. Add it to the robot
        with `robot.add(part.assembly("pcb_esp32_1"), loc=...)` or pass `loc` here. A fresh
        assembly is built on every call: the STEP file needs one product per placed copy so the
        manual gets the names `pcb_esp32_1/shield`, `pcb_esp32_2/shield` ..."""
        a = cq.Assembly(name=name, loc=loc)
        for leaf, shape in self.subs:
            col = FINISHES.get(finish_of(leaf), ("#999999", "body"))[0]
            a.add(shape, name=leaf, color=cq.Color(*rgb(col)))
        return a

    def hole_points(self, loc=None):
        """Hole centres as cq.Vectors, moved by `loc` if given."""
        return [_apply(loc, cq.Vector(h.x, h.y, h.z)) for h in self.holes]

    def point(self, name, loc=None):
        return _apply(loc, cq.Vector(*self.points[name].at))


def _apply(loc, v):
    if loc is None:
        return v
    from OCP.gp import gp_Pnt
    p = gp_Pnt(v.x, v.y, v.z).Transformed(loc.wrapped.Transformation())
    return cq.Vector(p.X(), p.Y(), p.Z())


def loc(x=0.0, y=0.0, z=0.0, rz=0.0, rx=0.0, ry=0.0):
    """A placement: rotate about x, then y, then z (degrees, about the part's own origin), then
    move to (x, y, z). The usual one-transform placement of a part into a robot frame."""
    L = cq.Location(cq.Vector(0, 0, 0))
    for ax, deg in (((1, 0, 0), rx), ((0, 1, 0), ry), ((0, 0, 1), rz)):
        if deg:
            L = cq.Location(cq.Vector(0, 0, 0), cq.Vector(*ax), deg) * L
    return cq.Location(cq.Vector(x, y, z)) * L


def frame_of(doc):
    """The frame text of a builder's docstring: everything after its first sentence, on one line."""
    return " ".join(doc.split()).split(". ", 1)[1]


def check_leaves(subs):
    """Every leaf names a known finish and appears once."""
    seen = set()
    for leaf, _ in subs:
        assert finish_of(leaf) in FINISHES, f"unknown finish in {leaf!r}"
        assert leaf not in seen, f"two sub-components called {leaf!r}"
        seen.add(leaf)
    return subs
