# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""ESP32 boards: DevKit V1 (30 pins, WROOM-32), Lolin S2 Mini, ESP32-S3 SuperMini.

Frame of every board here: origin at the centre of the board's underside, z = 0 on that face,
+x towards the antenna end, the USB connector at the -x end, +y to the left seen from above
with +x pointing away from you. Sources: SOURCES.md, sections "ESP32 boards" and "Packages".
"""
from . import bits
from .bits import Bag
from .core import Hole, Part, Point, check_leaves
from .geom import box, cbox, cut

# ---- ESP32-WROOM-32 module (Espressif datasheet v3.8, figure 7)
WROOM = dict(l=25.5, w=18.0, h=3.1, pcb=0.8, shield_l=17.6, shield_w=15.8, pad_pitch=1.27)


def wroom32(b, x_end, z, toward=-1):
    """The module lying flat with its antenna end at x_end and its pad end towards `toward`."""
    m = WROOM
    x0, x1 = sorted((x_end, x_end + toward * m["l"]))
    b.add("mask_black.module", box(x0, x1, -m["w"] / 2, m["w"] / 2, z, z + m["pcb"]))
    # the can sits over the pad end; the antenna area (bare module PCB) is the rest
    xs1 = x_end + toward * (m["l"] - 0.9)
    xs0 = xs1 - toward * m["shield_l"]
    a, c = sorted((xs0, xs1))
    b.add("shield", box(a, c, -m["shield_w"] / 2, m["shield_w"] / 2, z + m["pcb"], z + m["h"]))
    # castellated pads: 14 down each long side over the can, 10 across the pad end
    xc = (a + c) / 2
    for sy in (-1, 1):
        for i in range(14):
            x = xc + (i - 6.5) * m["pad_pitch"]
            b.add("gold", cbox(x, sy * (m["w"] / 2 + 0.25), z, 0.9, 0.5, 0.06))
    for i in range(10):
        y = (i - 4.5) * m["pad_pitch"]
        b.add("gold", cbox(xs1 + toward * 1.15, y, z, 0.5, 0.9, 0.06))
    return (a, c)


def esp32_devkit_v1(detail="full", usb="micro", bridge="ch340", headers=True):
    """ESP32 DevKit V1, 30 pins (DOIT layout and its clones), headers soldered pointing down."""
    L, W, T = 51.8, 28.2, 1.6
    row_y, n, first = 12.7, 15, 6.7          # rows at +-12.7; first pin 6.7 from the antenna end
    b = Bag()
    board = bits.pcb(L, W, T, r=0.8)
    hx, hy, hd = L / 2 - 2.2, W / 2 - 2.2, 2.8
    holes = [Hole(sx * hx, sy * hy, T, hd, note="[measure] corner hole") for sx in (1, -1) for sy in (1, -1)]
    b.add("mask_black", board)
    wroom32(b, L / 2, T)
    x_first = L / 2 - first
    x0 = x_first - (n - 1) * 2.54
    if headers:
        for sy in (1, -1):
            if detail == "full":
                bits.male_header(b, x0, sy * row_y, n, T, 0.0, down=True)
            else:
                b.add("plastic_black.header", cbox(x0 + (n - 1) * 1.27, sy * row_y, -2.54, n * 2.54, 2.54, 2.54))
    if usb == "micro":
        bits.usb_micro(b, -L / 2 - 0.6, 0.0, T, outward=-1)
    else:
        bits.usb_c(b, -L / 2 - 0.6, 0.0, T, outward=-1)
    if detail == "full":
        for h in holes:
            for k, v in bits.hole_ring(h.x, h.y, T, hd, 0.6).items():
                b.add(k, v)
        for sy in (1, -1):                                   # EN and BOOT beside the USB socket
            bits.tact(b, -L / 2 + 3.6, sy * 7.6, T, size=(3.0, 4.0, 1.5), cap=(1.2, 1.8, 0.5))
        bits.sot223(b, -12.0, 5.6, T)                        # AMS1117-3.3
        if bridge == "ch340":
            bits.chip(b, -6.5, -5.6, T, bits.SOP16W, leads="two")
        else:
            bits.chip(b, -7.0, -5.6, T, bits.QFN5, leads="none")
        bits.chip(b, -15.0, -5.0, T, (2.7, 1.6, 1.1), leads="none")       # SOD-123 diode
        bits.led(b, -19.5, -9.6, T)                          # power LED (red)
        b.add("plastic_blue.led", cbox(-19.5, 9.6, T, 1.6, 0.8, 0.6))     # user LED, GPIO2
        bits.passives(b, [(-17.5, 2.0), (-17.5, -2.0), (-3.0, 3.0, True), (-1.2, 3.0, True), (-3.0, -0.8),
                          (-14.5, -8.9), (-10.0, 9.6), (-7.5, 9.6), (-18.0, 6.5, True), (-1.5, -9.5)], T)
        bits.passives(b, [(-5.6, 1.2), (-16.0, 9.6, True)], T, bits.R1206)
    subs = check_leaves(b.subs(["mask_black", "mask_black.module", "shield", "plastic_black.header", "gold"]))
    return Part(
        key="esp32_devkit_v1", title="ESP32 DevKit V1, 30 pins (ESP32-WROOM-32)", prefix="pcb_",
        frame="origin at the centre of the board underside; +x to the antenna end, USB at -x; header "
              "pins point down (-z); +y is the left row seen from above",
        subs=subs, nominal=(L, W, None), nominal_src="esp32_devkit_v1",
        mass_g=10.0, mass_src="[measure] typical listing, the projects use 9.6 to 10 g",
        holes=holes,
        points={"usb": Point((-L / 2 - 0.6, 0.0, T + 1.3), (-1, 0, 0), "USB mouth"),
                "antenna": Point((L / 2 - 3.5, 0.0, T + 0.8), (1, 0, 0), "keep metal away from here"),
                "pin1_left": Point((x_first, row_y, 0.0), (0, 0, -1), "first pin of the +y row, antenna end"),
                "pin1_right": Point((x_first, -row_y, 0.0), (0, 0, -1), "first pin of the -y row, antenna end")},
        dims={"board_mm": ((L, W, T), "esp32_devkit_v1"), "row_spacing_mm": (2 * row_y, "[measure] 1 inch on most clones"),
              "pins_per_row": (n, "esp32_devkit_v1"), "first_pin_from_antenna_end_mm": (first, "esp32_devkit_v1 [measure]"),
              "module_mm": ((WROOM["l"], WROOM["w"], WROOM["h"]), "wroom32")},
        detail=detail)


def esp32_s2_mini(detail="full", headers=False):
    """Lolin (Wemos) S2 Mini: ESP32-S2FN4R2, USB-C, 2 x 2 rows of 8 pads, two holes at the top."""
    L, W, T = 34.3, 25.4, 1.6
    b = Bag()
    board = bits.pcb(L, W, T, r=0.4)
    board = cut(board, box(-L / 2 - 1, -L / 2 + 5.5, W / 2 - 1.2, W / 2 + 1, -1, T + 1))   # side notch
    b.add("mask_blue", board)
    hx, hy, hd = L / 2 - 2.5, W / 2 - 2.5, 2.0
    holes = [Hole(hx, sy * hy, T, hd, note="drawing: 2.5 from the edge, 20.4 apart") for sy in (1, -1)]
    xs = [-L / 2 + 5.9 + i * 2.54 for i in range(8)]       # [measure] pad rows along x
    rows = (11.43, 8.89, -8.89, -11.43)
    if detail == "full":
        for h in holes:
            for k, v in bits.hole_ring(h.x, h.y, T, hd, 0.5).items():
                b.add(k, v)
        for y in rows:
            if headers:
                bits.male_header(b, xs[0], y, 8, T, 0.0, down=True)
            else:
                bits.pads(b, xs[0], y, 8, T)
        bits.chip(b, 3.0, 0.0, T, (7.0, 7.0, 0.9), leads="none")         # ESP32-S2FN4R2, QFN56
        b.add("shield", cbox(-3.8, 4.0, T, 3.2, 2.5, 0.8))                 # 40 MHz crystal
        bits.chip(b, -7.5, -4.0, T, (2.9, 1.6, 1.1), leads="two")          # 3.3 V regulator, SOT-23-5
        for sy in (1, -1):
            bits.tact(b, -L / 2 + 3.2, sy * 6.6, T, size=(3.0, 4.0, 1.5), cap=(1.2, 1.8, 0.5))   # 0 and RST
        bits.led(b, -6.0, -4.5, T)
        bits.passives(b, [(-5.5, -1.5), (-3.0, -3.8, True), (7.5, 4.6), (7.5, -4.6), (-0.5, 4.6, True),
                          (-8.0, 1.5), (-8.5, 4.6, True)], T)
    bits.usb_c(b, -L / 2 - 0.5, 0.0, T, outward=-1)
    subs = check_leaves(b.subs(["mask_blue"]))
    return Part(
        key="esp32_s2_mini", title="Lolin S2 Mini (ESP32-S2)", prefix="pcb_",
        frame="origin at the centre of the board underside; +x to the antenna end (the two holes), "
              "USB-C at -x; pads in four rows along x",
        subs=subs, nominal=(L, W, None), nominal_src="esp32_s2_mini",
        mass_g=3.0, mass_src="[measure] estimate: FR4 volume plus parts",
        holes=holes,
        points={"usb": Point((-L / 2 - 0.5, 0.0, T + 1.6), (-1, 0, 0), "USB-C mouth"),
                "antenna": Point((L / 2 - 4.0, 0.0, T), (1, 0, 0), "keep metal away from here")},
        dims={"board_mm": ((L, W, T), "esp32_s2_mini; thickness [measure]"),
              "hole_pitch_mm": (2 * hy, "esp32_s2_mini"), "hole_dia_mm": (hd, "esp32_s2_mini"),
              "pad_rows_y_mm": (rows, "[measure] D1 mini style rows 0.9 inch and 0.7 inch apart")},
        detail=detail)


def esp32_s3_supermini(detail="full", headers=False):
    """ESP32-S3 SuperMini: bare ESP32-S3FH4R2, USB-C at one end, 2 x 9 side pins, ceramic antenna."""
    L, W, T = 22.52, 18.0, 1.2
    b = Bag()
    b.add("mask_black", bits.pcb(L, W, T, r=0.5))
    x0, rows = -L / 2 + 1.1, (7.62, -7.62)          # [measure]
    if detail == "full":
        for y in rows:
            if headers:
                bits.male_header(b, x0, y, 9, T, 0.0, down=True)
            else:
                bits.pads(b, x0, y, 9, T, d=0.9, ring=0.4)
        bits.chip(b, 2.5, 0.0, T, (7.0, 7.0, 0.9), leads="none")          # ESP32-S3FH4R2, QFN56
        b.add("plastic_white.antenna", cbox(L / 2 - 1.6, 0.0, T, 1.6, 3.2, 1.1))   # ceramic chip antenna
        b.add("shield", cbox(-2.6, 1.9, T, 2.0, 1.6, 0.6))               # crystal
        bits.chip(b, 7.8, -4.5, T, (2.9, 1.6, 1.1), leads="two", rot=True)   # regulator
        for sy in (1, -1):
            bits.tact(b, -2.6, sy * 4.4, T, size=(3.0, 2.0, 1.2), cap=(1.0, 1.0, 0.4))   # BOOT, RST
        bits.led(b, -2.5, 0.0, T, rot=True)
        bits.passives(b, [(8.0, 2.5, True), (8.0, 5.0, True)], T)
    bits.usb_c(b, -L / 2 - 0.4, 0.0, T, outward=-1)
    subs = check_leaves(b.subs(["mask_black"]))
    return Part(
        key="esp32_s3_supermini", title="ESP32-S3 SuperMini", prefix="pcb_",
        frame="origin at the centre of the board underside; +x to the antenna end, USB-C at -x; "
              "the two pin rows run along x",
        subs=subs, nominal=(L, W, None), nominal_src="esp32_s3_supermini",
        mass_g=2.0, mass_src="[measure] estimate: FR4 volume plus parts",
        points={"usb": Point((-L / 2 - 0.4, 0.0, T + 1.6), (-1, 0, 0), "USB-C mouth"),
                "antenna": Point((L / 2 - 1.6, 0.0, T), (1, 0, 0), "ceramic antenna")},
        dims={"board_mm": ((L, W, T), "esp32_s3_supermini; thickness [measure]"),
              "pin_rows_y_mm": (rows, "[measure]"), "pins_per_row": (9, "[measure] 18 side pins in all")},
        detail=detail)
