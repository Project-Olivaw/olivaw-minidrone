"""Small drawing kit shared by the three picture scripts in this folder (matplotlib, no symbols library)."""
from __future__ import annotations

import math
import tomllib
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import Circle, FancyArrowPatch, Polygon, Rectangle

HERE = Path(__file__).resolve().parent
P = tomllib.loads((HERE.parent / "params.toml").read_text())
C = {"wire": "#1f2933", "power": "#c62828", "v33": "#e07b00", "gnd": "#1f2933", "sig": "#1565c0", "part": "#1f2933",
     "fill": "#f1f3f5", "board": "#1d3557", "ccw": "#d95f02", "cw": "#1b7f6b", "muted": "#6c757d", "ok": "#2e7d32",
     "bad": "#c62828", "pad": "#c9a227", "solder": "#9aa5b1", "led": "#6a4c93"}


def canvas(w: float, h: float, xlim: tuple[float, float], ylim: tuple[float, float]):
    fig, ax = plt.subplots(figsize=(w, h))
    ax.set_xlim(*xlim)
    ax.set_ylim(*ylim)
    ax.set_aspect("equal")
    ax.axis("off")
    return fig, ax


def save(fig, name: str) -> None:
    for ext in ("svg", "png"):
        fig.savefig(HERE / f"{name}.{ext}", dpi=150, bbox_inches="tight", facecolor="white")
    plt.close(fig)
    print(f"wrote {HERE / name}.svg and .png")


def wire(ax, pts, color=None, lw=1.8):
    xs, ys = zip(*pts, strict=True)
    ax.plot(xs, ys, color=color or C["wire"], lw=lw, solid_capstyle="round", solid_joinstyle="round")


def dot(ax, x, y, color=None):
    ax.add_patch(Circle((x, y), 0.09, color=color or C["wire"], zorder=5))


def text(ax, x, y, s, size=10, color=None, ha="center", va="center", weight="normal", **kw):
    ax.text(x, y, s, fontsize=size, color=color or C["part"], ha=ha, va=va, weight=weight, **kw)


def resistor(ax, x, y, name, value, vertical=True, length=1.4):
    """Centred on (x, y). Returns its two ends."""
    w, half = 0.36, length / 2
    if vertical:
        ax.add_patch(Rectangle((x - w / 2, y - half * 0.6), w, length * 0.6, facecolor="white", edgecolor=C["part"], lw=1.6, zorder=3))
        wire(ax, [(x, y + half), (x, y + half * 0.6)])
        wire(ax, [(x, y - half), (x, y - half * 0.6)])
        text(ax, x + 0.32, y + 0.17, name, 9, ha="left", weight="bold")
        text(ax, x + 0.32, y - 0.2, value, 9, ha="left")
        return (x, y + half), (x, y - half)
    ax.add_patch(Rectangle((x - half * 0.6, y - w / 2), length * 0.6, w, facecolor="white", edgecolor=C["part"], lw=1.6, zorder=3))
    wire(ax, [(x - half, y), (x - half * 0.6, y)])
    wire(ax, [(x + half, y), (x + half * 0.6, y)])
    text(ax, x, y + 0.42, name, 9, weight="bold")
    text(ax, x, y - 0.45, value, 9)
    return (x - half, y), (x + half, y)


def capacitor(ax, x, y, name, value, polar=False, length=1.4):
    """Vertical, centred on (x, y): top end is +. Returns (top, bottom)."""
    half, w, g = length / 2, 0.5, 0.09
    wire(ax, [(x, y + half), (x, y + g)])
    wire(ax, [(x, y - half), (x, y - g)])
    wire(ax, [(x - w / 2, y + g), (x + w / 2, y + g)], lw=2.4)
    wire(ax, [(x - w / 2, y - g), (x + w / 2, y - g)], lw=2.4)
    if polar:
        text(ax, x - 0.42, y + 0.3, "+", 12, color=C["power"], weight="bold")
    text(ax, x + 0.36, y + 0.18, name, 9, ha="left", weight="bold")
    text(ax, x + 0.36, y - 0.2, value, 9, ha="left")
    return (x, y + half), (x, y - half)


def diode(ax, x, y, name, value, led=False, up=True, length=1.4, label_left=False):
    """Vertical, centred on (x, y). `up`: current flows upwards (the cathode bar is at the top)."""
    half, s = length / 2, 0.24
    k = 1 if up else -1
    wire(ax, [(x, y + half), (x, y + k * s if up else y + s)])
    wire(ax, [(x, y - half), (x, y - s if up else y + k * s)])
    ax.add_patch(Polygon([(x - s, y - k * s), (x + s, y - k * s), (x, y + k * s)], closed=True,
                         facecolor=C["led"] if led else C["part"], edgecolor=C["part"], zorder=3))
    wire(ax, [(x - s, y + k * s), (x + s, y + k * s)], lw=2.4)
    lx, ha = (x - 0.4, "right") if label_left else (x + 0.4, "left")
    text(ax, lx, y + 0.18, name, 9, ha=ha, weight="bold")
    text(ax, lx, y - 0.2, value, 9, ha=ha)
    return (x, y + half), (x, y - half)


def ground(ax, x, y):
    wire(ax, [(x, y), (x, y - 0.25)])
    for i, w in enumerate((0.36, 0.24, 0.12)):
        wire(ax, [(x - w, y - 0.25 - i * 0.11), (x + w, y - 0.25 - i * 0.11)], lw=1.8)


def rail(ax, x, y, name, color):
    """A named supply arrow pointing up at (x, y)."""
    wire(ax, [(x, y), (x, y + 0.3)], color=color)
    wire(ax, [(x - 0.25, y + 0.3), (x + 0.25, y + 0.3)], color=color, lw=2.4)
    text(ax, x, y + 0.55, name, 9.5, color=color, weight="bold")


def chip(ax, x0, y0, w, h, name, sub=""):
    ax.add_patch(Rectangle((x0, y0), w, h, facecolor=C["fill"], edgecolor=C["part"], lw=1.8, zorder=2))
    text(ax, x0 + w / 2, y0 + h / 2 + (0.18 if sub else 0), name, 10, weight="bold", zorder=4)
    if sub:
        text(ax, x0 + w / 2, y0 + h / 2 - 0.2, sub, 8.5, zorder=4)


def spin_arrow(ax, x, y, r, ccw, color, lw=2.2):
    a0, a1 = (30, 300) if ccw else (150, -120)
    t = [math.radians(a0 + (a1 - a0) * k / 40) for k in range(41)]
    ax.plot([x + r * math.cos(a) for a in t], [y + r * math.sin(a) for a in t], color=color, lw=lw)
    end, before = t[-1], t[-3]
    ax.add_patch(FancyArrowPatch((x + r * math.cos(before), y + r * math.sin(before)), (x + r * math.cos(end), y + r * math.sin(end)),
                                 arrowstyle="-|>", mutation_scale=16, color=color, lw=lw))


def arrow(ax, a, b, color=None, lw=1.6, scale=14):
    ax.add_patch(FancyArrowPatch(a, b, arrowstyle="-|>", mutation_scale=scale, color=color or C["muted"], lw=lw, zorder=6))
