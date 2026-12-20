"""Draw the two maps of the drone (SVG + PNG).

    cd sim && uv run python ../hardware/schematics/gen_layout.py

04-motor-layout   seen from above: which motor is which, which way it turns, wires, propeller, GPIO
10-find-the-pads  where ground, 3.3 V and battery plus are on the bare board, to find polarity with the beep
05-board-by-function   which designators belong together. It is NOT a picture of the real board:
                  no source gives the placement of the parts. The silkscreen is the authority.
"""
from __future__ import annotations

from matplotlib.patches import Circle, FancyBboxPatch, Polygon, Rectangle

from draw import C, P, arrow, canvas, save, spin_arrow, text

PINS, FRAME = P["pins"], P["frame"]


def motor_layout() -> None:
    """Seen from above, nose up the page. Body axes: x forward, y left."""
    half, prop_r, core = FRAME["motor_square_mm"] / 2, P["props"]["diameter_mm"] / 2, FRAME["core_size_mm"] / 2
    fig, ax = canvas(8.6, 10.6, (-half - prop_r - 34, half + prop_r + 34), (-half - prop_r - 62, half + prop_r + 62))
    ax.add_patch(Rectangle((-core, -core), 2 * core, 2 * core, facecolor=C["board"], edgecolor="none"))
    for m in P["motor"]:
        sx, sy = m["sign_xy"]
        ax.plot([-sy * core * 0.9, -sy * half], [sx * core * 0.9, sx * half], color=C["board"], lw=9, solid_capstyle="round")
    dk = P["devkit"]["size_mm"]
    ax.add_patch(Rectangle((-dk[1] / 2, -dk[0] / 2), dk[1], dk[0], facecolor="#3d5a80", edgecolor="white", lw=1.2))
    ax.add_patch(Rectangle((-9, dk[0] / 2 - 25.5), 18, 25.5, facecolor="#98a6b3", edgecolor="none"))
    text(ax, 0, dk[0] / 2 - 12, "radio\nmodule", 8.5, color="white")
    ax.add_patch(Rectangle((-4, -dk[0] / 2 - 2), 8, 6, facecolor="#c0c7cf", edgecolor="none"))
    text(ax, 0, -6, "ESP32\nDevKit", 10, color="white", weight="bold")
    text(ax, 0, -half - prop_r - 54, "TAIL: the USB connector and the battery plug", 10, weight="bold")
    ax.add_patch(Polygon([(-6, core + 12), (6, core + 12), (0, core + 24)], closed=True, facecolor=C["power"], edgecolor="none"))
    text(ax, 0, half + prop_r + 54, "FRONT (+x): the antenna end of the DevKit", 10.5, color=C["power"], weight="bold")
    for i, m in enumerate(P["motor"]):
        sx, sy = m["sign_xy"]
        px, py = -sy * half, sx * half                      # page x = -body y (left is left), page y = body x
        ccw = m["spin"] > 0
        color = C["ccw"] if ccw else C["cw"]
        ax.add_patch(Circle((px, py), prop_r, facecolor=color, alpha=0.13, edgecolor=color, lw=1.5))
        ax.add_patch(Circle((px, py), 4.2, facecolor=C["gnd"], edgecolor="none"))
        spin_arrow(ax, px, py, prop_r * 0.62, ccw, color)
        label = (f"{m['name']}  {m['position']}\n{m['net']}, GPIO {PINS[f'motor_m{i + 1}_gpio']}\n"
                 f"{'counter-clockwise' if ccw else 'clockwise'}\n{m['wires']} wires\npropeller {m['prop']}")
        text(ax, px + (prop_r * 0.25) * (1 if px > 0 else -1), py + (prop_r + 4) * (1 if sx > 0 else -1), label, 9.5,
             va="bottom" if sx > 0 else "top", linespacing=1.35)
    x0 = -half - prop_r - 18
    arrow(ax, (x0, -10), (x0, 14))
    text(ax, x0 - 3, 4, "x", 10, color=C["muted"], ha="right")
    arrow(ax, (x0 + 12, -10), (x0 - 12, -10))
    text(ax, x0, -14, "y (left)", 9.5, color=C["muted"], va="top")
    ax.set_title("Motor layout, seen from above\nNothing here was checked on the real kit: prove each motor with the propellers off "
                 "(docs/07)", fontsize=10.5)
    save(fig, "04-motor-layout")


BLOCKS = [
    # title, lines, x, y, w, h, colour
    ("Power", ["U2 battery plug (PH 2.0, 2 pins)", "U1 regulator ME6118A33PG (SOT-89)", "C10, C11 470 uF electrolytic",
               "C5, C7 22 uF (0805)", "C6, C8 100 nF (0603)", "R9 1 k + LED1: power light"], 0.3, 6.6, 5.6, 3.9, C["power"]),
    ("Battery measurement", ["R11 10 k (to VBAT)", "R10 33 k (to ground)", "C9 100 nF"], 6.3, 8.6, 5.4, 1.9, C["sig"]),
    ("Controller", ["H1, H2: two 1 x 15 female headers", "BOARD1: ESP32 DevKit, plugged in last"], 6.3, 6.6, 5.4, 1.8, C["board"]),
    ("Attitude sensor", ["MPU1: MPU-6500 module, 10 pads", "only 6 are needed: VCC, GND, SCL,", "SDA, ADO, NCS"], 12.1, 8.6, 5.6, 1.9, C["cw"]),
    ("Spare connectors (optional)", ["H3 receiver header (3 pins)", "U7..U10 brushless ESC plugs (3 pins)"], 12.1, 6.6, 5.6, 1.8, C["muted"]),
]
CHANNELS = [("M4 front left", "PWM4", ["Q4", "R7 47 ohm", "R8 10 k", "D4", "C4 100 nF", "R15 1 k + LED5", "U6 motor plug"]),
            ("M1 front right", "PWM1", ["Q1", "R1 47 ohm", "R2 10 k", "D1", "C1 100 nF", "R12 1 k + LED2", "U3 motor plug"]),
            ("M3 rear left", "PWM3", ["Q3", "R5 47 ohm", "R6 10 k", "D3", "C3 100 nF", "R14 1 k + LED4", "U5 motor plug"]),
            ("M2 rear right", "PWM2", ["Q2", "R3 47 ohm", "R4 10 k", "D2", "C2 100 nF", "R13 1 k + LED3", "U4 motor plug"])]


def block(ax, title, lines, x, y, w, h, color) -> None:
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0.02,rounding_size=0.15", facecolor="white", edgecolor=color, lw=2))
    text(ax, x + 0.2, y + h - 0.32, title, 10, color=color, ha="left", weight="bold")
    for i, line in enumerate(lines):
        text(ax, x + 0.2, y + h - 0.78 - i * 0.42, line, 8.8, ha="left")


def board_by_function() -> None:
    fig, ax = canvas(13.0, 8.2, (0, 18), (-0.9, 11.4))
    text(ax, 9, 11.0, "The parts of the board, grouped by what they do", 12, weight="bold")
    for b in BLOCKS:
        block(ax, *b)
    for k, (name, net, lines) in enumerate(CHANNELS):
        x = 0.3 + k * 4.4
        block(ax, f"{net}: {name}", lines, x, 2.2, 4.2, 4.0, C["ccw"] if k in (1, 2) else C["cw"])
    text(ax, 9, 1.45, "This is a map by function, NOT a picture of the board. Where each part sits is printed on the board itself:",
         10, color=C["bad"], weight="bold")
    text(ax, 9, 0.85, "find the designator (R7, C4, Q1 ...) in white print next to its pads. The silkscreen is the authority.",
         10, color=C["bad"], weight="bold")
    text(ax, 9, 0.1, "Each motor channel should sit near the arm of its motor; that was not checked on the real board.", 9, color=C["muted"])
    save(fig, "05-board-by-function")


def find_the_pads() -> None:
    """The two header footprints seen from above, with the pads every check starts from."""
    fig, ax = canvas(11.5, 7.2, (-9.5, 13.5), (-10.4, 3.2))
    ax.add_patch(Rectangle((-3.4, -9.0), 6.8, 11.0, facecolor=C["board"], edgecolor="none", alpha=0.12))
    marks = {("H1", 2): ("VP: battery divider", C["sig"]), ("H1", 11): ("D14: gate of Q4", C["sig"]), ("H1", 12): ("D12: gate of Q3", C["sig"]),
             ("H1", 13): ("D13: gate of Q2", C["sig"]), ("H1", 14): ("GND", C["gnd"]), ("H1", 15): ("VIN: not battery plus", C["muted"]),
             ("H2", 13): ("D15: gate of Q1", C["sig"]), ("H2", 14): ("GND", C["gnd"]), ("H2", 15): ("3V3", C["v33"])}
    for row, x, side in (("H1", -2.2, -1), ("H2", 2.2, 1)):
        text(ax, x, 1.55, row, 10, weight="bold")
        for i in range(1, 16):
            y = 1.0 - (i - 1) * 0.62
            label, color = marks.get((row, i), ("", "#b8c0c8"))
            ax.add_patch(Circle((x, y), 0.2 if label else 0.14, facecolor=color, edgecolor="none"))
            text(ax, x - side * 0.55, y, str(i), 7.5, color=C["muted"])
            if label:
                text(ax, x + side * 0.6, y, label, 9.2, color=color, ha="left" if side > 0 else "right",
                     weight="bold" if label in ("GND", "3V3") else "normal")
    text(ax, 0, 2.5, "FRONT: pin 1 of both rows, the antenna end of the DevKit", 10, color=C["power"], weight="bold")
    ax.add_patch(Rectangle((-1.1, -9.9), 2.2, 1.1, facecolor="#f4f1e8", edgecolor="#8d99a6", lw=1.5))
    text(ax, 0, -9.35, "U2", 9.5, weight="bold")
    text(ax, 1.5, -9.35, "battery plug, at the TAIL", 9.2, ha="left")
    notes = ["GROUND: the pad of pin 14 in either row,", "the second pad from the tail end.", "",
             "3.3 V: pin 15 of H2, the last pad at the tail.", "",
             "BATTERY PLUS: the pad of U2 that does NOT", "beep to ground. It is not on any header pad.", "",
             "Beep = continuity mode, board NOT powered."]
    for i, line in enumerate(notes):
        text(ax, 6.2, -1.3 - i * 0.5, line, 9.4, ha="left", weight="bold" if line[:3] in ("GRO", "3.3", "BAT") else "normal")
    text(ax, 2.0, -10.2 + 0.0, "", 8)
    ax.set_title("The pads every check starts from, seen from above (bare board, print side up)", fontsize=11)
    save(fig, "10-find-the-pads")


if __name__ == "__main__":
    find_the_pads()
    motor_layout()
    board_by_function()
