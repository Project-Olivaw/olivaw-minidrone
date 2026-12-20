"""Draw the small pictures that sit beside a step of the manual (SVG + PNG). Drawings, not photographs.

    cd sim && uv run python ../hardware/schematics/gen_tiles.py

Each tile shows the part of that step, large, with the one thing to get right.
"""
from __future__ import annotations

from matplotlib.patches import Circle, Ellipse, FancyBboxPatch, Polygon, Rectangle

from draw import C, arrow, canvas, save, spin_arrow, text

BOARD, DARK, CAP, TAN = "#2f6f4f", "#33373d", "#d7dbe0", "#c8a678"


def tile(name: str):
    fig, ax = canvas(6.0, 5.0, (0, 12), (0, 10))
    ax.add_patch(FancyBboxPatch((0.2, 0.2), 11.6, 9.6, boxstyle="round,pad=0.02,rounding_size=0.3", facecolor=BOARD, alpha=0.14,
                                edgecolor="none"))
    return fig, ax, name


def pad(ax, x, y, w=1.3, h=1.7):
    ax.add_patch(Rectangle((x - w / 2, y - h / 2), w, h, facecolor=C["pad"], edgecolor="none"))


def chip2(ax, x, y, w=3.0, h=1.4, body=DARK, caps=True, zorder=3):
    ax.add_patch(Rectangle((x - w / 2, y - h / 2), w, h, facecolor=body, edgecolor="none", zorder=zorder))
    if caps:
        for s in (-1, 1):
            ax.add_patch(Rectangle((x + s * (w / 2 - 0.3) - 0.3, y - h / 2), 0.6, h, facecolor=CAP, edgecolor="none", zorder=zorder + 1))


def fillets(ax, x, y, w=3.0):
    for s in (-1, 1):
        ax.add_patch(Ellipse((x + s * (w / 2 + 0.25), y), 0.8, 1.0, facecolor=C["solder"], edgecolor="#6b7682", zorder=5))


def tapes() -> None:
    fig, ax, name = tile("t-a1-tapes")
    for i, (label, n) in enumerate((("47 ohm", 4), ("10 k", 5), ("1 k", 5), ("33 k", 1), ("100 nF", 7))):
        y = 8.6 - i * 1.6
        ax.add_patch(Rectangle((0.8, y - 0.5), 7.2, 1.0, facecolor="#f4f1e8", edgecolor="#8d99a6", lw=1.2))
        for k in range(n):
            ax.add_patch(Rectangle((1.2 + k * 0.95, y - 0.22), 0.6, 0.44, facecolor=DARK if i < 4 else TAN, edgecolor="none"))
        text(ax, 8.4, y, label, 12, ha="left", weight="bold")
    text(ax, 6, 0.75, "write the value on every tape; open one at a time", 9.5)
    save(fig, name)


def resistor() -> None:
    fig, ax, name = tile("t-b1-resistor")
    for x in (4.3, 7.7):
        pad(ax, x, 6.2, 1.6, 2.2)
    chip2(ax, 6, 6.2, 4.4, 1.9)
    fillets(ax, 6, 6.2, 4.4)
    text(ax, 6, 8.9, "0603: 1.6 x 0.8 mm, either way round", 11, weight="bold")
    text(ax, 6, 3.6, "47 ohm    10 k    1 k    33 k", 13, weight="bold", color=C["sig"])
    text(ax, 6, 2.3, "all four values look the same:", 10)
    text(ax, 6, 1.4, "measure one of each tape before soldering", 10)
    save(fig, name)


def capacitor() -> None:
    fig, ax, name = tile("t-b2-capacitor")
    for x in (2.2, 4.8):
        pad(ax, x, 6.0, 1.3, 1.9)
    chip2(ax, 3.5, 6.0, 3.4, 1.6, body=TAN)
    for x in (7.2, 10.4):
        pad(ax, x, 6.0, 1.5, 2.6)
    chip2(ax, 8.8, 6.0, 4.2, 2.3, body=TAN)
    text(ax, 3.5, 8.3, "100 nF", 12, weight="bold")
    text(ax, 3.5, 7.5, "0603", 10)
    text(ax, 8.8, 8.6, "22 uF", 12, weight="bold")
    text(ax, 8.8, 7.8, "0805, bigger", 10)
    text(ax, 6, 3.0, "no marking, no polarity", 11, weight="bold")
    text(ax, 6, 1.8, "C5 and C7 are the two big ones", 10)
    save(fig, name)


def diode() -> None:
    fig, ax, name = tile("t-b3-diode")
    for x in (3.4, 8.6):
        pad(ax, x, 5.8, 1.6, 2.0)
    for s in (-1, 1):
        ax.add_patch(Rectangle((6 + s * 2.4 - 0.5, 5.4), 1.0, 0.8, facecolor=CAP, edgecolor="none", zorder=2))
    chip2(ax, 6, 5.8, 4.2, 2.2, caps=False)
    ax.add_patch(Rectangle((4.3, 4.7), 0.55, 2.2, facecolor="white", edgecolor="none", zorder=5))
    text(ax, 3.4, 8.4, "bar = cathode", 12, color=C["bad"], weight="bold")
    arrow(ax, (3.9, 8.0), (4.5, 7.05), C["bad"])
    text(ax, 3.2, 3.6, "this pad should beep to", 10)
    text(ax, 3.2, 2.8, "BATTERY PLUS", 11, color=C["bad"], weight="bold")
    text(ax, 8.8, 3.6, "this pad goes to", 10)
    text(ax, 8.8, 2.8, "the motor plug", 11, weight="bold")
    text(ax, 6, 1.5, "bar on the part over the bar printed on the board", 10, weight="bold")
    text(ax, 6, 0.75, "backwards = a short across the battery", 9.5, color=C["bad"])
    save(fig, name)


def bridge() -> None:
    fig, ax, name = tile("t-b4-bridge")
    for cx, good in ((3.2, True), (8.8, False)):
        ax.add_patch(Rectangle((cx - 1.7, 5.2), 3.4, 2.0, facecolor=DARK, edgecolor="none", zorder=3))
        for dx in (-1.05, 1.05):
            pad(ax, cx + dx, 4.2, 1.0, 1.5)
            ax.add_patch(Rectangle((cx + dx - 0.3, 4.3), 0.6, 1.0, facecolor=CAP, edgecolor="none", zorder=4))
        pad(ax, cx, 8.2, 1.0, 1.5)
        ax.add_patch(Rectangle((cx - 0.3, 7.1), 0.6, 1.0, facecolor=CAP, edgecolor="none", zorder=4))
        if not good:
            ax.add_patch(Ellipse((cx, 4.2), 3.0, 1.1, facecolor=C["solder"], edgecolor="#6b7682", zorder=6))
        text(ax, cx, 2.6, "clean: three separate joints" if good else "bridge: flux, then braid", 10,
             color=C["ok"] if good else C["bad"], weight="bold")
    text(ax, 6, 9.35, "Q1 .. Q4 (SOT-23)", 11, weight="bold")
    text(ax, 6, 1.3, "check between the two legs on the same side", 10)
    save(fig, name)


def led() -> None:
    fig, ax, name = tile("t-b5-led")
    chip2(ax, 6, 6.0, 4.4, 2.2, body="#f3e9c6")
    ax.add_patch(Circle((6, 6.0), 0.7, facecolor="#ffd54a", edgecolor="none", zorder=6))
    for (x0, x1, color, label) in ((1.4, 4.0, C["bad"], "RED probe"), (10.6, 8.0, DARK, "BLACK probe")):
        ax.plot([x0, x1], [8.9, 6.6], color=color, lw=5, solid_capstyle="round", zorder=7)
        text(ax, x0 + (0.6 if x0 < 6 else -0.6), 9.4, label, 10.5, color=color, weight="bold")
    text(ax, 3.4, 4.0, "anode", 11, weight="bold")
    text(ax, 8.6, 4.0, "CATHODE", 11, weight="bold", color=C["bad"])
    text(ax, 6, 2.6, "diode mode: when the LED glows,", 10)
    text(ax, 6, 1.7, "the BLACK probe is on its cathode", 10, weight="bold")
    save(fig, name)


def battery() -> None:
    fig, ax, name = tile("t-d1-battery")
    ax.add_patch(Rectangle((0.8, 5.0), 4.6, 2.6, facecolor="#3a66c4", edgecolor="none"))
    text(ax, 3.1, 6.3, "1S LiPo", 11, color="white", weight="bold")
    for y, color in ((6.9, C["bad"]), (5.7, DARK)):
        ax.plot([5.4, 8.2], [y, y], color=color, lw=3)
    ax.add_patch(Rectangle((8.2, 5.2), 1.6, 2.2, facecolor="#f4f1e8", edgecolor="#8d99a6", lw=1.5))
    ax.add_patch(Rectangle((9.9, 2.2), 1.7, 2.0, facecolor="#f2c230", edgecolor="#8d99a6", lw=1.2))
    text(ax, 10.75, 3.2, "4.0 V", 10, weight="bold")
    ax.plot([9.0, 10.3], [6.9, 4.2], color=C["bad"], lw=2.2)
    ax.plot([9.0, 10.9], [5.7, 4.2], color=DARK, lw=2.2)
    text(ax, 6, 9.0, "measure the plug BEFORE it goes in", 11, weight="bold")
    text(ax, 4.9, 3.4, "a plus reading: the red probe", 10)
    text(ax, 4.9, 2.6, "is on the plus contact", 10)
    text(ax, 6, 1.1, "wire colours and plug keys are NOT a proof", 10, color=C["bad"], weight="bold")
    save(fig, name)


def first_power() -> None:
    fig, ax, name = tile("t-d2-power")
    ax.add_patch(Rectangle((1.0, 5.6), 4.2, 2.6, facecolor="#f2c230", edgecolor="#8d99a6", lw=1.2))
    ax.add_patch(Rectangle((1.4, 6.5), 3.4, 1.3, facecolor="#dfe8d8", edgecolor="#8d99a6"))
    text(ax, 3.1, 7.15, "3.30 V", 14, weight="bold")
    for k, (label, color) in enumerate((("3V3 pad", C["v33"]), ("GND pad", DARK))):
        ax.add_patch(Circle((8.0, 7.6 - k * 1.6), 0.38, facecolor=color, edgecolor="none"))
        text(ax, 8.7, 7.6 - k * 1.6, label, 10.5, ha="left", weight="bold")
        ax.plot([5.2, 7.6], [6.4 + (0.5 if k == 0 else -0.3), 7.6 - k * 1.6], color=C["bad"] if k == 0 else DARK, lw=2.2)
    ax.add_patch(Circle((2.2, 3.4), 0.5, facecolor="#2ecc71", edgecolor="none"))
    text(ax, 3.1, 3.4, "LED1 on", 10.5, ha="left", weight="bold")
    for k in range(4):
        ax.add_patch(Circle((6.6 + k * 0.9, 3.4), 0.34, facecolor="#9aa5b1", edgecolor="none"))
    text(ax, 10.3, 3.4, "dark", 10.5, ha="left", weight="bold")
    text(ax, 6, 9.2, "good: 3.2 to 3.4 V", 12, color=C["ok"], weight="bold")
    text(ax, 6, 1.5, "motor LEDs dark, nothing warm after 10 s", 10)
    save(fig, name)


def flag() -> None:
    fig, ax, name = tile("t-e2-flag")
    ax.add_patch(Rectangle((4.9, 1.6), 2.2, 4.4, facecolor="#b9c0c7", edgecolor="#6b7682"))
    ax.add_patch(Rectangle((5.8, 6.0), 0.4, 2.2, facecolor="#fbfbfb", edgecolor="#6b7682"))
    ax.add_patch(Polygon([(6.2, 7.3), (8.6, 7.6), (8.6, 6.6), (6.2, 6.9)], closed=True, facecolor="#f28c28", edgecolor="none"))
    spin_arrow(ax, 3.0, 7.6, 1.2, True, C["ccw"])
    text(ax, 9.5, 7.1, "tape flag", 10.5, ha="left", weight="bold")
    text(ax, 2.4, 4.4, "NO", 16, color=C["bad"], weight="bold")
    text(ax, 2.4, 3.4, "propeller", 11, color=C["bad"], weight="bold")
    text(ax, 9.6, 3.6, "one motor", 10)
    text(ax, 9.6, 2.8, "at a time", 10)
    text(ax, 6, 0.85, "the right motor, its LED, the right way round", 10, weight="bold")
    save(fig, name)


if __name__ == "__main__":
    for draw_one in (tapes, resistor, capacitor, diode, bridge, led, battery, first_power, flag):
        draw_one()
