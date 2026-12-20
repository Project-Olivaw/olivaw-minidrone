"""Draw the circuit of the XW_Z1 V2.0 drone board, in our own drawing (SVG + PNG).

    cd sim && uv run python ../hardware/schematics/gen_schematics.py

01-power          battery plug, regulator, the two supply rails, the battery divider
02-motor-channel  one of the four identical motor switches, with the table of the four
03-devkit-imu     which DevKit pin goes where, the IMU module, the receiver header

Read from the vendor's schematic SCH_XW_Z1_V2.0.pdf (docs/reverse-engineering/01-sources.md) and
redrawn; nothing was measured on a board. Values and GPIO numbers come from hardware/params.toml.
"""
from __future__ import annotations

from draw import C, P, canvas, capacitor, chip, diode, dot, ground, rail, resistor, save, text, wire

PW, PINS = P["power"], P["pins"]


def kohm(ohm: int) -> str:
    return f"{ohm // 1000} k" if ohm >= 1000 else f"{ohm} ohm"


def power() -> None:
    fig, ax = canvas(13.5, 6.6, (-1.2, 21.5), (-2.4, 6.2))
    top, bot = 4.0, 0.0
    # battery plug
    chip(ax, -0.9, 1.2, 1.5, 1.8, "U2", "PH 2.0")
    text(ax, -0.15, 0.85, "battery, 1S LiPo", 8.5, color=C["muted"])
    text(ax, 0.75, 2.62, "1 +", 8.5, ha="left", color=C["power"])
    text(ax, 0.75, 1.62, "2 -", 8.5, ha="left")
    wire(ax, [(0.6, 2.4), (1.5, 2.4), (1.5, top), (9.0, top)], C["power"])
    wire(ax, [(0.6, 1.4), (1.5, 1.4), (1.5, bot), (20.4, bot)])
    text(ax, 2.2, top + 0.3, "VBAT", 10, color=C["power"], weight="bold")
    ground(ax, 1.5, bot)
    # input capacitors
    for x, (name, value, polar) in zip((3.2, 5.0, 6.8), (("C10", "470 uF", True), ("C5", "22 uF", False), ("C6", "100 nF", False)), strict=True):
        a, b = capacitor(ax, x, 2.0, name, value, polar)
        wire(ax, [a, (x, top)], C["power"])
        wire(ax, [b, (x, bot)])
        dot(ax, x, top, C["power"])
        dot(ax, x, bot)
    # regulator
    chip(ax, 9.0, 3.2, 2.4, 1.6, "U1", PW["ldo"])
    text(ax, 9.25, 3.45, "VIN", 8, ha="left")
    text(ax, 11.15, 3.45, "VOUT", 8, ha="right")
    text(ax, 10.2, 2.95, "GND", 8)
    wire(ax, [(10.2, 3.2), (10.2, bot)])
    dot(ax, 10.2, bot)
    wire(ax, [(11.4, top), (20.4, top)], C["v33"])
    text(ax, 12.4, top + 0.3, "+3V3", 10, color=C["v33"], weight="bold")
    for x, (name, value, polar) in zip((13.0, 14.8, 16.6), (("C11", "470 uF", True), ("C7", "22 uF", False), ("C8", "100 nF", False)), strict=True):
        a, b = capacitor(ax, x, 2.0, name, value, polar)
        wire(ax, [a, (x, top)], C["v33"])
        wire(ax, [b, (x, bot)])
        dot(ax, x, top, C["v33"])
        dot(ax, x, bot)
    # power LED
    a, b = resistor(ax, 18.6, 3.0, "R9", kohm(PW["motor_led_ohm"]), length=1.2)
    wire(ax, [a, (18.6, top)], C["v33"])
    dot(ax, 18.6, top, C["v33"])
    c, d = diode(ax, 18.6, 1.3, "LED1", "power", led=True, up=False, length=1.4)
    wire(ax, [b, c])
    wire(ax, [d, (18.6, bot)])
    dot(ax, 18.6, bot)
    wire(ax, [(20.4, top), (20.4, 4.6)], C["v33"])
    text(ax, 20.4, 5.3, "to the DevKit's\n3V3 pin, the IMU", 8.5, color=C["v33"])
    # divider
    wire(ax, [(2.4, bot - 0.0), (2.4, bot)])
    text(ax, 10.0, 5.6, "Power: the battery feeds the motors directly and everything else through the 3.3 V regulator", 11, weight="bold")
    text(ax, 10.0, -1.9,
         "The DevKit's VIN / 5 V pin is NOT fed from the battery: it only reaches pin 2 of the spare connector U9. "
         "With USB plugged in,\nthe DevKit's own regulator also drives +3V3, in parallel with U1. "
         "Motors run from VBAT only: no battery, no motors.", 9, color=C["muted"])
    save(fig, "01-power")


def divider() -> None:
    fig, ax = canvas(7.4, 5.6, (-2.8, 7.2), (-1.6, 6.4))
    rail(ax, 0, 5.0, "VBAT", C["power"])
    a, b = resistor(ax, 0, 4.2, "R11", kohm(PW["divider_top_ohm"]))
    wire(ax, [(0, 5.0), a], C["power"])
    c, d = resistor(ax, 0, 1.6, "R10", kohm(PW["divider_bottom_ohm"]))
    wire(ax, [b, c])
    dot(ax, 0, 2.9)
    wire(ax, [(0, 2.9), (4.2, 2.9)], C["sig"])
    e, f = capacitor(ax, 2.4, 1.6, "C9", "100 nF")
    wire(ax, [e, (2.4, 2.9)])
    dot(ax, 2.4, 2.9, C["sig"])
    wire(ax, [d, (0, 0.6), (2.4, 0.6), f])
    ground(ax, 0, 0.6)
    chip(ax, 4.2, 2.3, 2.6, 1.2, f"GPIO {PINS['vbat_adc_gpio']}", "DevKit pin VP")
    top, bottom = PW["divider_top_ohm"], PW["divider_bottom_ohm"]
    text(ax, 2.2, 5.9, "Battery voltage divider", 11, weight="bold")
    text(ax, 2.2, -1.0, f"pin = VBAT x {bottom // 1000} / {(top + bottom) // 1000}:  4.2 V -> {4.2 * bottom / (top + bottom):.2f} V,  "
                        f"3.5 V -> {3.5 * bottom / (top + bottom):.2f} V", 9, color=C["muted"])
    save(fig, "01b-battery-divider")


def motor_channel() -> None:
    fig, ax = canvas(12.5, 7.4, (-3.4, 17.2), (-3.6, 7.6))
    top, node = 6.0, 2.6
    rail(ax, 6.0, top, "VBAT", C["power"])
    wire(ax, [(3.6, top), (11.4, top)], C["power"])
    # flyback diode, capacitor, LED branch, motor: all between VBAT and the switched node
    a, b = diode(ax, 3.6, 4.3, "D", PW["flyback_diode"], up=True, length=3.4, label_left=True)
    c, d = capacitor(ax, 6.0, 4.3, "C", "100 nF", length=3.4)
    e, f = resistor(ax, 8.4, 5.1, "R", kohm(PW["motor_led_ohm"]), length=1.6)
    g, h = diode(ax, 8.4, 3.5, "LED", "on while it runs", led=True, up=False, length=1.6)
    wire(ax, [f, g])
    chip(ax, 10.5, 3.4, 1.8, 1.8, "motor", "plug U")
    text(ax, 12.45, 4.85, "pin 2: +", 8.5, ha="left", color=C["power"])
    text(ax, 12.45, 3.75, "pin 1: switched", 8.5, ha="left")
    wire(ax, [(11.4, top), (11.4, 5.2)], C["power"])
    wire(ax, [(11.4, 3.4), (11.4, node)])
    wire(ax, [(3.6, node), (11.4, node)])
    for x in (3.6, 6.0, 8.4):
        dot(ax, x, top, C["power"])
        dot(ax, x, node)
    wire(ax, [b, (3.6, node)])
    wire(ax, [d, (6.0, node)])
    wire(ax, [h, (8.4, node)])
    # MOSFET
    wire(ax, [(6.0, node), (6.0, 1.7)])
    chip(ax, 5.1, 0.3, 1.8, 1.4, "Q", PW["mosfet"])
    text(ax, 6.25, 1.5, "D", 8, ha="left")
    text(ax, 6.25, 0.5, "S", 8, ha="left")
    text(ax, 5.3, 1.0, "G", 8, ha="left")
    wire(ax, [(6.0, 0.3), (6.0, -0.6)])
    ground(ax, 6.0, -0.6)
    # gate
    p, q = resistor(ax, 1.6, 1.0, "Rg", kohm(PW["gate_series_ohm"]), vertical=False, length=1.8)
    wire(ax, [q, (5.1, 1.0)], C["sig"])
    wire(ax, [(-2.2, 1.0), p], C["sig"])
    text(ax, -2.3, 1.0, "PWM", 10, color=C["sig"], weight="bold", ha="right")
    r, s = resistor(ax, 3.8, -0.4, "Rpd", kohm(PW["gate_pulldown_ohm"]), length=1.4)
    wire(ax, [r, (3.8, 1.0)])
    dot(ax, 3.8, 1.0, C["sig"])
    wire(ax, [s, (3.8, -1.4), (6.0, -1.4)])
    text(ax, 1.6, -1.9, "the pull-down keeps the motor off\nwhile the GPIO is not driven", 8.5, color=C["muted"])
    text(ax, 6.6, 7.2, "One motor channel (there are four, identical)", 11, weight="bold")
    rows = [("", "PWM net", "GPIO", "Q", "Rg", "Rpd", "D", "C", "R", "LED", "plug")]
    table = {"PWM1": ("Q1", "R1", "R2", "D1", "C1", "R12", "LED2", "U3"), "PWM2": ("Q2", "R3", "R4", "D2", "C2", "R13", "LED3", "U4"),
             "PWM3": ("Q3", "R5", "R6", "D3", "C3", "R14", "LED4", "U5"), "PWM4": ("Q4", "R7", "R8", "D4", "C4", "R15", "LED5", "U6")}
    for i, m in enumerate(P["motor"], 1):
        rows.append((f"{m['name']} {m['position']}", m["net"], str(PINS[f"motor_m{i}_gpio"]), *table[m["net"]]))
    widths = (3.6, 1.6, 1.2, 1.0, 1.0, 1.1, 1.0, 1.0, 1.1, 1.3, 1.2)
    for r_i, row in enumerate(rows):
        x = -3.0
        for cell, w in zip(row, widths, strict=True):
            text(ax, x + (0.1 if cell is row[0] else w / 2), -2.45 - r_i * 0.42 + 2.1 - 2.1, cell, 8.6,
                 ha="left" if cell is row[0] else "center", weight="bold" if r_i == 0 else "normal")
            x += w
    save(fig, "02-motor-channel")


def devkit_imu() -> None:
    fig, ax = canvas(13.0, 8.4, (-6.6, 14.2), (-9.2, 3.0))
    left = [("EN", ""), ("VP", f"battery divider (GPIO {PINS['vbat_adc_gpio']})"), ("VN", ""), ("D34", ""), ("D35", ""), ("D32", ""),
            ("D33", ""), ("D25", ""), ("D26", ""), ("D27", ""), ("D14", "PWM4: M4 front left"), ("D12", "PWM3: M3 rear left"),
            ("D13", "PWM2: M2 rear right"), ("GND", "ground"), ("VIN", "+5V net: only to U9 pin 2")]
    right = [("D23", "IMU SDA (MOSI)"), ("D22", ""), ("TX0", "USB serial"), ("RX0", "USB serial"), ("D21", ""), ("D19", "IMU ADO (MISO)"),
             ("D18", "IMU SCL (clock)"), ("D5", "IMU NCS (chip select)"), ("TX2", ""), ("RX2", ""), ("D4", "H3 pin 1 (receiver)"),
             ("D2", "the DevKit's own LED"), ("D15", "PWM1: M1 front right"), ("GND", "ground"), ("3V3", "+3V3 from U1")]
    chip(ax, 0, -8.2, 4.4, 9.4, "", "")
    text(ax, 2.2, 1.55, "antenna end: FRONT", 8.5, color=C["muted"])
    text(ax, 2.2, -8.55, "USB connector: TAIL", 8.5, color=C["muted"])
    text(ax, 2.2, -3.5, "ESP32\nDevKit V1\n30 pins", 11, weight="bold")
    for i, (pin, use) in enumerate(left):
        y = 0.6 - i * 0.6
        color = C["sig"] if use.startswith(("PWM", "battery")) else C["v33"] if "5V" in use else C["wire"]
        text(ax, 0.15, y, pin, 8.5, ha="left")
        text(ax, -0.25, y, f"{i + 1}", 7.5, ha="right", color=C["muted"])
        if use:
            wire(ax, [(-0.7, y), (-1.5, y)], color)
            text(ax, -1.65, y, use, 8.8, ha="right", color=color)
    for i, (pin, use) in enumerate(right):
        y = 0.6 - i * 0.6
        color = C["sig"] if use.startswith(("IMU", "PWM", "H3")) else C["v33"] if "3V3" in use else C["wire"]
        text(ax, 4.25, y, pin, 8.5, ha="right")
        text(ax, 4.65, y, f"{i + 1}", 7.5, ha="left", color=C["muted"])
        if use:
            wire(ax, [(5.1, y), (5.9, y)], color)
            text(ax, 6.05, y, use, 8.8, ha="left", color=color)
    text(ax, -3.4, 1.9, "header H1", 9.5, weight="bold")
    text(ax, 7.8, 1.9, "header H2", 9.5, weight="bold")
    # IMU module
    chip(ax, 10.6, -4.2, 3.2, 4.6, "", "")
    text(ax, 12.2, 0.72, "IMU module MPU1", 9.5, weight="bold")
    imu = [("1 VCC", "+3V3"), ("2 GND", "ground"), ("3 SCL", "D18"), ("4 SDA", "D23"), ("5 EDA", "not used"), ("6 ECL", "not used"),
           ("7 ADO", "D19"), ("8 INT", "not used"), ("9 NCS", "D5"), ("10 FSYNC", "not used")]
    for i, (pin, to) in enumerate(imu):
        y = 0.05 - i * 0.44
        text(ax, 10.75, y, pin, 8.3, ha="left")
        text(ax, 13.65, y, to, 8.3, ha="right", color=C["muted"] if to == "not used" else C["sig"])
    chip(ax, 10.6, -7.6, 3.2, 2.2, "", "")
    text(ax, 12.2, -5.15, "receiver header H3", 9.5, weight="bold")
    for i, (pin, to) in enumerate((("1 signal", "D4"), ("2 power", "VBAT"), ("3 ground", "GND"))):
        text(ax, 10.75, -5.85 - i * 0.55, pin, 8.3, ha="left")
        text(ax, 13.65, -5.85 - i * 0.55, to, 8.3, ha="right", color=C["sig"])
    text(ax, 3.8, 2.6, "The DevKit's 30 pins: 13 are used, the rest are not connected on the drone board", 11, weight="bold")
    text(ax, 3.8, -9.0, "Pin numbers count from the antenna end, as on the vendor's schematic. The names printed on YOUR DevKit are the "
                        "authority: boards differ.", 8.8, color=C["muted"])
    save(fig, "03-devkit-imu")


if __name__ == "__main__":
    power()
    divider()
    motor_channel()
    devkit_imu()
