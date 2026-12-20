"""Draw the soldering technique pictures of the manual (SVG + PNG). Drawings, not photographs.

    cd sim && uv run python ../hardware/schematics/gen_soldering.py

06-two-pad-part   the four moves for a resistor, capacitor, diode or LED
07-joints         what a good joint looks like from the side, and three bad ones
08-polarity       the four parts that have a right way round, and how to find the pad that
                  matches with a multimeter when the print on the board is not clear
09-three-leads    SOT-23 (the MOSFETs) and SOT-89 (the regulator)
"""
from __future__ import annotations

from matplotlib.patches import Circle, Ellipse, FancyBboxPatch, Polygon, Rectangle

from draw import C, arrow, canvas, save, text

BOARD = "#2f6f4f"


def pads(ax, x, y, gap=1.5, w=0.9, h=1.1):
    for s in (-1, 1):
        ax.add_patch(Rectangle((x + s * gap / 2 - w / 2 + s * w / 2 - w / 2 * s, y - h / 2), w, h, facecolor=C["pad"], edgecolor="none"))


def part(ax, x, y, w=1.9, h=0.8, color="#33373d", ends=True):
    ax.add_patch(Rectangle((x - w / 2, y - h / 2), w, h, facecolor=color, edgecolor="none", zorder=3))
    if ends:
        for s in (-1, 1):
            ax.add_patch(Rectangle((x + s * (w / 2 - 0.18) - 0.18, y - h / 2), 0.36, h, facecolor="#d7dbe0", edgecolor="none", zorder=4))


def iron(ax, x, y, ang=1, label=False):
    ax.add_patch(Polygon([(x, y), (x + ang * 0.22, y + 0.4), (x + ang * 1.0, y + 1.45), (x + ang * 0.72, y + 1.65), (x, y + 0.5)],
                         closed=True, facecolor="#8d99a6", edgecolor="#5b6570", zorder=6))
    if label:
        text(ax, x + ang * 1.25, y + 1.85, "iron", 8.5, color=C["muted"])


def blob(ax, x, y, r=0.34):
    ax.add_patch(Ellipse((x, y), 2 * r, 1.5 * r, facecolor=C["solder"], edgecolor="#6b7682", zorder=5))


def panel(ax, x0, title, n):
    ax.add_patch(FancyBboxPatch((x0, 0), 5.2, 5.6, boxstyle="round,pad=0.02,rounding_size=0.15", facecolor=BOARD, edgecolor="none", alpha=0.18))
    ax.add_patch(Circle((x0 + 0.55, 5.05), 0.34, facecolor=C["sig"], edgecolor="none"))
    text(ax, x0 + 0.55, 5.05, str(n), 11, color="white", weight="bold")
    text(ax, x0 + 1.1, 5.05, title, 10, ha="left", weight="bold")


def two_pad_part() -> None:
    fig, ax = canvas(13.5, 4.6, (-0.3, 22.6), (-1.6, 6.0))
    cx = [2.6, 8.2, 13.8, 19.4]
    titles = ["Tin ONE pad", "Slide the part in", "Solder the other end", "Go back to the first"]
    notes = ["touch pad and solder together\nfor a second: a small dome",
             "melt the dome again, push the part\ninto it with tweezers, lift the iron,\nhold still two seconds",
             "iron on pad and end cap,\nfeed a little solder",
             "one more second with fresh flux\nso both ends are shiny and concave"]
    for i, (x, title, note) in enumerate(zip(cx, titles, notes, strict=True)):
        panel(ax, x - 2.6, title, i + 1)
        y = 2.6
        for s in (-1, 1):
            ax.add_patch(Rectangle((x + s * 0.95 - 0.5, y - 0.6), 1.0, 1.2, facecolor=C["pad"], edgecolor="none"))
        text(ax, x, -0.75, note, 8.6, color=C["part"], linespacing=1.3)
    blob(ax, cx[0] - 0.95, 2.6)
    iron(ax, cx[0] - 0.95, 2.75, 1, label=True)
    part(ax, cx[1] + 0.9, 2.6)
    arrow(ax, (cx[1] + 1.6, 3.55), (cx[1] + 0.4, 3.55), C["sig"])
    blob(ax, cx[1] - 1.05, 2.6)
    iron(ax, cx[1] - 1.2, 2.75, -1)
    part(ax, cx[2], 2.6)
    blob(ax, cx[2] - 1.1, 2.6, 0.3)
    blob(ax, cx[2] + 1.1, 2.6, 0.3)
    iron(ax, cx[2] + 1.25, 2.75, 1)
    part(ax, cx[3], 2.6)
    blob(ax, cx[3] - 1.1, 2.6, 0.3)
    blob(ax, cx[3] + 1.1, 2.6, 0.3)
    iron(ax, cx[3] - 1.25, 2.75, -1)
    save(fig, "06-two-pad-part")


def joints() -> None:
    fig, ax = canvas(13.0, 3.6, (-0.3, 21.5), (-1.4, 4.4))
    cases = [("Good", C["ok"], "a concave ramp from the pad\nup the end cap, shiny"),
             ("Too little", C["bad"], "the end cap is bare:\nadd flux and solder"),
             ("Ball", C["bad"], "a round ball that does not wet\nthe pad: more heat, flux"),
             ("Tombstone", C["bad"], "one end lifted: heat the\nsoldered end, press it down")]
    for i, (title, color, note) in enumerate(cases):
        x = 2.5 + i * 5.3
        ax.add_patch(Rectangle((x - 2.3, 0.6), 4.6, 0.35, facecolor=BOARD, edgecolor="none"))
        for s in (-1, 1):
            ax.add_patch(Rectangle((x + s * 1.2 - 0.7, 0.95), 1.4, 0.12, facecolor=C["pad"], edgecolor="none"))
        if i == 3:
            ax.add_patch(Polygon([(x - 1.25, 1.07), (x - 0.55, 1.07), (x + 0.75, 2.35), (x + 0.3, 2.85)], closed=True, facecolor="#33373d"))
            ax.add_patch(Polygon([(x - 1.9, 1.07), (x - 1.25, 1.07), (x - 0.9, 1.5)], closed=True, facecolor=C["solder"]))
        else:
            ax.add_patch(Rectangle((x - 1.2, 1.07), 2.4, 0.85, facecolor="#33373d", edgecolor="none"))
            for s in (-1, 1):
                ax.add_patch(Rectangle((x + s * 1.05 - 0.15, 1.07), 0.3, 0.85, facecolor="#d7dbe0", edgecolor="none"))
                if i == 0:
                    ax.add_patch(Polygon([(x + s * 1.2, 1.07), (x + s * 1.85, 1.07), (x + s * 1.2, 1.85)], closed=True, facecolor=C["solder"]))
                elif i == 1 and s == -1:
                    ax.add_patch(Polygon([(x + s * 1.2, 1.07), (x + s * 1.85, 1.07), (x + s * 1.2, 1.85)], closed=True, facecolor=C["solder"]))
                elif i == 1:
                    ax.add_patch(Polygon([(x + s * 1.3, 1.07), (x + s * 1.85, 1.07), (x + s * 1.5, 1.2)], closed=True, facecolor=C["solder"]))
                elif i == 2:
                    ax.add_patch(Circle((x + s * 1.6, 1.42), 0.36, facecolor=C["solder"], edgecolor="#6b7682"))
        text(ax, x, 3.6, title, 11, color=color, weight="bold")
        text(ax, x, -0.5, note, 8.8, linespacing=1.3)
    save(fig, "07-joints")


def polarity() -> None:
    fig, ax = canvas(13.5, 5.4, (-0.3, 22.6), (-2.4, 6.2))
    names = ["D1..D4 (SOD-123)", "LED1..LED5 (0805)", "C10, C11 (electrolytic)", "Battery plug U2"]
    for i, name in enumerate(names):
        panel(ax, i * 5.6, name, i + 1)
    # diode
    x = 2.6
    part(ax, x, 3.0, 2.2, 1.1, ends=False)
    ax.add_patch(Rectangle((x - 0.95, 2.45), 0.3, 1.1, facecolor="white", edgecolor="none", zorder=5))
    for s in (-1, 1):
        ax.add_patch(Rectangle((x + s * 1.35 - 0.3, 2.75), 0.6, 0.5, facecolor="#d7dbe0", edgecolor="none"))
    text(ax, x - 0.85, 4.0, "bar = cathode", 8.8, color=C["bad"], weight="bold")
    text(ax, x, 1.2, "the bar end goes on the pad\nthat connects to VBAT (battery +)", 8.6, linespacing=1.3)
    # LED
    x = 8.2
    part(ax, x, 3.0, 1.9, 1.0, color="#f3e9c6")
    text(ax, x, 4.05, "find the cathode with the meter:", 8.6, weight="bold")
    text(ax, x, 1.15, "diode mode, red probe on one end,\nblack on the other. When it glows,\nBLACK is on the cathode", 8.6, linespacing=1.3)
    # electrolytic
    x = 13.8
    ax.add_patch(Polygon([(x - 1.2, 1.9), (x + 0.8, 1.9), (x + 1.2, 2.3), (x + 1.2, 3.9), (x + 0.8, 4.3), (x - 1.2, 4.3)], closed=True,
                         facecolor="#33373d", edgecolor="none"))
    ax.add_patch(Circle((x, 3.1), 1.0, facecolor="#c7ccd2", edgecolor="none"))
    ax.add_patch(Polygon([(x - 1.0, 3.1), (x - 0.71, 2.39), (x - 0.71, 3.81)], closed=True, facecolor="#22252a"))
    ax.add_patch(Rectangle((x - 1.0, 2.39), 0.29, 1.42, facecolor="#22252a", edgecolor="none"))
    text(ax, x - 1.65, 3.1, "-", 16, color=C["part"], weight="bold")
    text(ax, x + 1.65, 3.1, "+", 14, color=C["bad"], weight="bold")
    text(ax, x, 1.15, "black mark on top = minus\ncut corners of the base = plus\nminus goes to ground", 8.6, linespacing=1.3)
    # battery plug
    x = 19.4
    ax.add_patch(Rectangle((x - 1.3, 2.3), 2.6, 1.7, facecolor="#f4f1e8", edgecolor="#8d99a6", lw=1.5))
    for s, lab, col in ((-1, "1  +", C["bad"]), (1, "2  -", C["part"])):
        ax.add_patch(Rectangle((x + s * 0.6 - 0.12, 2.6), 0.24, 1.1, facecolor="#b08d57", edgecolor="none"))
        text(ax, x + s * 0.6, 4.35, lab, 9.5, color=col, weight="bold")
    text(ax, x, 1.15, "pin 1 is battery plus on the board.\nBattery leads are NOT standard:\ncheck yours before plugging", 8.6, linespacing=1.3)
    text(ax, 11.1, -1.2, "If the print on the board is not clear, the board tells you: with the meter on continuity, the pad that beeps "
                         "to the battery plug's pin 2 is ground.", 9.3, weight="bold")
    text(ax, 11.1, -1.85, "LED1 cathode and the minus of C10 and C11 go to ground. Each diode's bar goes to battery plus (pin 1). "
                          "LED2..LED5: see the manual, step B5.", 9.3)
    save(fig, "08-polarity")


def three_leads() -> None:
    fig, ax = canvas(11.0, 4.6, (-0.3, 18.0), (-1.8, 6.0))
    panel(ax, 0, "Q1..Q4: SOT-23", 1)
    panel(ax, 5.8, "U1: SOT-89, legs and a tab", 2)
    panel(ax, 11.6, "How to solder both", 3)
    x = 2.6
    ax.add_patch(Rectangle((x - 1.1, 2.3), 2.2, 1.3, facecolor="#33373d", edgecolor="none"))
    for px, py in ((x - 0.7, 1.75), (x + 0.7, 1.75), (x, 4.15)):
        ax.add_patch(Rectangle((px - 0.22, py - 0.4), 0.44, 0.8, facecolor="#d7dbe0", edgecolor="none"))
    text(ax, x, 0.9, "one leg on one side, two on the\nother: it only fits one way round", 8.6, linespacing=1.3)
    x = 8.4
    ax.add_patch(Rectangle((x - 1.4, 2.3), 2.8, 1.5, facecolor="#33373d", edgecolor="none"))
    for dx in (-0.9, 0, 0.9):
        ax.add_patch(Rectangle((x + dx - 0.2, 1.6), 0.4, 0.75, facecolor="#d7dbe0", edgecolor="none"))
    ax.add_patch(Rectangle((x - 0.55, 3.8), 1.1, 0.55, facecolor="#d7dbe0", edgecolor="none"))
    text(ax, x, 4.62, "tab", 8.5, color=C["muted"])
    text(ax, x, 0.9, "the wide tab sits on the wide pad;\nprinted side up", 8.6, linespacing=1.3)
    text(ax, 14.2, 2.75, "1  tin ONE pad (a corner leg)\n2  melt it, set the part square\n    with tweezers, let it cool\n"
                         "3  check it sits flat and straight\n4  solder the other legs\n5  U1: heat the tab pad longer,\n    it is a big piece of copper", 8.8,
         linespacing=1.45)
    text(ax, 8.6, -1.1, "A bridge between two legs: add flux, touch it with a clean iron tip, or soak it up with desoldering braid.", 9.3)
    save(fig, "09-three-leads")


if __name__ == "__main__":
    two_pad_part()
    joints()
    polarity()
    three_leads()
