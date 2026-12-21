# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Small sensor and interface boards: GY-6500 (MPU-6500), GY-91, PCA9685 servo driver, 0.96 inch
SSD1306 OLED.

Frame of every board here: origin at the centre of the board's underside, z = 0 on that face,
x along the long side. Where each board's pins and holes are is in its docstring and `points`.
Sources: SOURCES.md, section "Sensor boards".
"""
from . import bits
from .bits import Bag
from .core import Hole, Part, Point, check_leaves
from .geom import cbox, cylz


def _imu_board(key, title, L, W, T, mask, n_pins, holes_xy, hole_d, chips, src, mass, headers, detail):
    b = Bag()
    b.add(mask, bits.pcb(L, W, T, r=0.5))
    row_y = -W / 2 + 1.27
    x0 = -(n_pins - 1) * 2.54 / 2
    holes = [Hole(x, y, T, hole_d, note="[measure]") for x, y in holes_xy]
    for h in holes:
        for k, v in bits.hole_ring(h.x, h.y, T, hole_d, 0.6).items():
            b.add(k, v)
    if headers:
        bits.male_header(b, x0, row_y, n_pins, T, 0.0, down=True)
    else:
        bits.pads(b, x0, row_y, n_pins, T, d=1.0, ring=0.45)
    chips(b, T)
    subs = check_leaves(b.subs([mask]))
    return b, Part(
        key=key, title=title, prefix="pcb_",
        frame=f"origin at the centre of the board underside; x along the {L} mm side; the pin row runs "
              "along x at the -y edge, the holes are at the +y edge; chip side up",
        subs=subs, nominal=(L, W, None), nominal_src=src, mass_g=mass, mass_src="[measure]",
        holes=holes,
        points={"pin1": Point((x0, row_y, 0.0), (0, 0, -1), "first pin, -x end of the row"),
                "chip": Point((0.0, 0.0, T), (0, 0, 1), "sensor centre; check the axis marks on the silkscreen")},
        dims={"board_mm": ((L, W, T), src), "pins": (n_pins, src), "pin_row_y_mm": (row_y, "[measure]"),
              "holes_mm": (holes_xy, "[measure]"), "hole_dia_mm": (hole_d, "[measure]")},
        detail=detail)


def gy6500(detail="full", headers=False):
    """GY-6500 breakout (MPU-6500): 25 x 15 mm, 10 pins along a long edge, two holes 10 mm apart."""
    def chips(b, T):
        bits.chip(b, 0.0, 1.0, T, (3.0, 3.0, 0.9), leads="none")      # MPU-6500, QFN 3 x 3
        if detail == "full":
            bits.chip(b, -9.5, 1.0, T, (2.9, 1.6, 1.1), leads="two")  # 3.3 V regulator, SOT-23
            bits.passives(b, [(4.5, 1.0, True), (6.0, 1.0, True), (-1.5, 3.8), (-3.5, -1.5), (3.0, -2.5),
                              (-10.0, -2.0, True)], T)
            bits.led(b, 8.5, -1.5, T)
    _, p = _imu_board("gy6500", "GY-6500 IMU breakout (MPU-6500)", 25.0, 15.0, 1.6, "mask_blue", 10,
                      [(-5.0, 5.0), (5.0, 5.0)], 2.2, chips, "gy6500", 2.0, headers, detail)
    return p


def gy91(detail="full", headers=False):
    """GY-91 (MPU-9250 + BMP280): 20.5 x 14.3 mm, 8 pins along a long edge, two holes."""
    def chips(b, T):
        bits.chip(b, -2.5, 0.8, T, (3.0, 3.0, 1.0), leads="none")     # MPU-9250, QFN 3 x 3
        b.add("shield.bmp280", cbox(3.5, 0.8, T, 2.0, 2.5, 0.95))       # BMP280 metal lid
        b.add("lens", cylz(4.0, 1.5, T + 0.95, T + 0.98, 0.4))          # its vent hole
        if detail == "full":
            bits.chip(b, -7.0, 0.0, T, (2.9, 1.6, 1.1), leads="two", rot=True)
            bits.passives(b, [(0.5, 3.0), (0.5, -1.5), (6.5, -1.2, True), (-5.0, -1.8)], T)
    _, p = _imu_board("gy91", "GY-91 IMU and barometer (MPU-9250, BMP280)", 20.5, 14.3, 1.6, "mask_purple", 8,
                      [(-7.5, 4.4), (7.5, 4.4)], 2.2, chips, "gy91", 2.0, headers, detail)
    return p


def pca9685(detail="full"):
    """PCA9685 16-channel PWM board (Adafruit 815 layout; the HiLetgo board copies it).
    Servo headers (4 groups of 3 x 4, pins up) along the -y edge, terminal block at +y,
    a 6-pin header at each end (x), four 2.5 mm holes."""
    L, W, T = 62.23, 25.4, 1.57
    b = Bag()
    b.add("mask_blue", bits.pcb(L, W, T, r=1.0))
    hx, hy = 55.88 / 2, 19.05 / 2
    holes = [Hole(sx * hx, sy * hy, T, 2.5, note="Adafruit CAD model") for sx in (1, -1) for sy in (1, -1)]
    for h in holes:
        for k, v in bits.hole_ring(h.x, h.y, T, 2.5, 0.5).items():
            b.add(k, v)
    for xc in (-20.31, -7.61, 7.63, 20.33):                      # 4 groups x 4 channels
        x0 = xc - 1.5 * 2.54
        if detail == "full":
            bits.male_header(b, x0, -11.29, 4, T, 0.0, down=False, rows=3)
        else:
            b.add("plastic_black.header", cbox(xc, -8.75, T, 10.16, 7.62, 2.54))
    if detail == "full":
        for sx in (1, -1):                                       # control headers at both ends
            bits.male_header(b, sx * 29.3, -6.35, 6, T, 0.0, down=False, axis="y")
        bits.screw_terminal(b, 0.0, 8.83, T, 2, pitch=3.5, depth=7.0, h=8.5, facing="+y", leaf="plastic_blue")
        bits.chip(b, 0.0, 0.26, T, (9.8, 4.4, 1.0), leads="two", rot=False)    # PCA9685, TSSOP-28
        b.add("shield.cap", cylz(-9.74, 8.92, T + 0.6, T + 5.4, 6.3))           # 1000 uF can
        b.add("plastic_black.cap", cbox(-9.74, 8.92, T, 6.6, 6.6, 0.6))
        bits.led(b, 12.0, 8.0, T)
        bits.chip(b, 9.0, 3.5, T, (4.0, 1.6, 0.6), leads="none")              # resistor arrays
        bits.chip(b, -9.0, 3.5, T, (4.0, 1.6, 0.6), leads="none")
        bits.passives(b, [(5.5, 0.5, True), (-5.5, 0.5, True), (15.0, 5.0), (-15.0, 3.0), (18.0, 9.0)], T)
        bits.pads(b, 22.0, 9.0, 3, T, pitch=1.8, d=0.6, ring=0.35)            # address jumpers A0-A2 (part)
    subs = check_leaves(b.subs(["mask_blue"]))
    return Part(
        key="pca9685", title="PCA9685 16-channel PWM and servo driver", prefix="pcb_",
        frame="origin at the centre of the board underside; x along the 62 mm side; servo headers along "
              "the -y edge (signal row outermost), terminal block at +y; parts and pins up",
        subs=subs, nominal=(L, W, None), nominal_src="pca9685", mass_g=9.0,
        mass_src="Adafruit 815 product page: 9 g with headers and terminal block",
        holes=holes,
        points={"terminal": Point((0.0, 12.33, T + 3.0), (0, 1, 0), "V+ terminal wire entries"),
                "servo_ch0": Point((-24.12, -11.29, T), (0, 0, 1), "channel 0 signal pin")},
        dims={"board_mm": ((L, W, T), "pca9685"), "hole_pattern_mm": ((55.88, 19.05), "pca9685"),
              "hole_dia_mm": (2.5, "pca9685")},
        detail=detail)


def ssd1306_096(detail="full", headers=True):
    """0.96 inch 128 x 64 OLED, SSD1306, 4-pin I2C (GND VCC SCL SDA) along the +y edge.
    The glass sits on a white tape over the board; a ribbon folds round the -y edge."""
    L, W, T = 28.0, 28.0, 1.2
    b = Bag()
    b.add("mask_blue", bits.pcb(L, W, T, r=0.5))
    h = 2.0
    hx = L / 2 - 2.0
    holes = [Hole(sx * hx, sy * hx, T, h, note="[measure]") for sx in (1, -1) for sy in (1, -1)]
    for hh in holes:
        for k, v in bits.hole_ring(hh.x, hh.y, T, h, 0.5).items():
            b.add(k, v)
    gx, gy, gt = 26.7, 19.3, 1.4                         # glass [measure]
    gcy = -1.0
    b.add("plastic_white.tape", cbox(0.0, gcy, T, gx - 1.0, gy - 1.0, 0.2))
    b.add("screen.glass", cbox(0.0, gcy, T + 0.2, gx, gy, gt))
    b.add("lens.active", cbox(0.0, gcy + 1.4, T + 0.2 + gt, 21.74, 10.86, 0.02))
    b.add("plastic_ivory.flex", cbox(0.0, gcy - gy / 2 - 0.6, T + 0.2, 12.0, 1.2, 0.15))
    if headers:
        if detail == "full":
            bits.male_header(b, -3 * 1.27, W / 2 - 1.6, 4, T, 0.0, down=True)
        else:
            b.add("plastic_black.header", cbox(0.0, W / 2 - 1.6, -2.54, 10.16, 2.54, 2.54))
    else:
        bits.pads(b, -3 * 1.27, W / 2 - 1.6, 4, T)
    subs = check_leaves(b.subs(["mask_blue"]))
    return Part(
        key="ssd1306_096", title="0.96 inch OLED, SSD1306, I2C", prefix="pcb_",
        frame="origin at the centre of the board underside; glass up (+z); the 4 pins along the +y edge "
              "point down; +y is the top of the picture on the screen",
        subs=subs, nominal=(L, W, None), nominal_src="ssd1306_096", mass_g=3.0, mass_src="[measure]",
        holes=holes,
        points={"screen": Point((0.0, gcy + 1.4, T + 0.2 + gt), (0, 0, 1), "centre of the 21.74 x 10.86 active area"),
                "pin1": Point((-3 * 1.27, W / 2 - 1.6, 0.0), (0, 0, -1), "GND on most boards: read the silkscreen")},
        dims={"board_mm": ((L, W, T), "ssd1306_096 [measure]"), "active_area_mm": ((21.74, 10.86), "ssd1306_096"),
              "glass_mm": ((gx, gy, gt), "[measure]"), "hole_dia_mm": (h, "ssd1306_096")},
        detail=detail)

