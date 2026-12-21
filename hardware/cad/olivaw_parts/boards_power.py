# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Motor drivers and regulators: L298N module, BTS7960 (IBT-2), TMC2209 step-stick, MP1584EN mini
buck, Pololu D24V90F5.

Frame: origin at the centre of the board's underside (BTS7960: of the heat sink's underside),
z = 0 there, x along the board. Sources: SOURCES.md, section "Drivers and regulators".
"""
from . import bits
from .bits import Bag
from .core import Hole, Part, Point, check_leaves
from .geom import box, cbox, cylz, fins, many


def _rings(b, holes, ring=0.6):
    for h in holes:
        for k, v in bits.hole_ring(h.x, h.y, h.z, h.dia, ring).items():
            b.add(k, v)


def _ecap(b, x, y, z, d, h, sleeve="plastic_black"):
    """Through-hole electrolytic capacitor: sleeve and a bare aluminium top with its vent cross."""
    b.add(f"{sleeve}.cap", cylz(x, y, z, z + h - 0.4, d))
    b.add("alu.cap", cylz(x, y, z + h - 0.4, z + h, d - 0.6))
    b.add("lens", cbox(x, y, z + h, d * 0.55, 0.25, 0.02))
    b.add("lens", cbox(x, y, z + h, 0.25, d * 0.55, 0.02))


def l298n(detail="full"):
    """Red L298N dual H-bridge module: black finned heat sink along -x with the L298N (Multiwatt15)
    bolted to it, motor terminals at +-y, the 3-way power terminal and the 6-pin control header at +x."""
    L, T, H = 43.0, 1.6, 27.0
    b = Bag()
    b.add("mask_red", bits.pcb(L, L, T, r=1.0))
    p = 37.0 / 2
    holes = [Hole(sx * p, sy * p, T, 3.0, note="[measure] 37 mm square") for sx in (1, -1) for sy in (1, -1)]
    _rings(b, holes)
    zs = T
    # heat sink: a back plate against the chip and fins standing out towards -x
    b.add("alu_black.sink", box(-9.5, -6.5, -11.5, 11.5, zs, H))
    b.add("alu_black.sink", fins(-21.0, -9.5, -11.5, 11.5, zs + 2.0, H, 6, 1.6, along="x"))
    b.add("alu_black.sink", box(-21.0, -9.5, -11.5, 11.5, zs, zs + 2.0))
    b.add("chip.l298", box(-6.5, -1.8, -10.0, 10.0, zs + 3.0, zs + 13.0))        # Multiwatt15, standing
    b.add("steel_dark.screw", many([cylz(0, 0, 0, 1.6, 5.5).rotate((0, 0, 0), (0, 1, 0), 90).translate((-1.8, 0, zs + 9.0))]))
    if detail == "full":
        b.add("gold", [box(-4.6 + (i % 2) * 1.4, -4.0 + (i % 2) * 1.4, -8.89 + i * 1.27 - 0.25, -8.89 + i * 1.27 + 0.25, zs, zs + 3.0)
                       for i in range(15)])
    for sy in (1, -1):                                              # motor A and motor B outputs
        bits.screw_terminal(b, -1.0, sy * (L / 2 - 3.9), zs, 2, pitch=5.0, depth=7.6, h=10.0,
                            facing="+y" if sy > 0 else "-y")
    bits.screw_terminal(b, L / 2 - 3.9, 9.0, zs, 3, pitch=5.0, depth=7.6, h=10.0, facing="+x")   # 12V GND 5V
    if detail == "full":
        bits.male_header(b, 17.5, -16.5, 6, T, 0.0, down=False, axis="y")        # ENA IN1 IN2 IN3 IN4 ENB
        for yy in (-16.5, -16.5 + 5 * 2.54):
            b.add("plastic_black.jumper", cbox(17.5 + 1.27, yy, T + 2.54 + 1.0, 5.0, 2.4, 5.0))
        bits.male_header(b, 4.0, 1.5, 2, T, 0.0, down=False, axis="x")           # 5V-EN jumper
        b.add("plastic_black.jumper", cbox(5.27, 1.5, T + 3.54, 5.0, 2.4, 5.0))
        _ecap(b, 8.0, -9.0, T, 8.0, 11.0)                                        # 220 uF
        _ecap(b, 8.0, 9.5, T, 6.3, 11.0)
        bits.sot223(b, 13.0, -2.5, T, rot=True)                                  # 78M05
        for i in range(8):                                                       # flyback diodes
            bits.chip(b, -3.5 + (i % 4) * 2.3, -6.0 if i < 4 else 6.0, T, (2.6, 1.4, 1.1), leads="none", rot=True)
        bits.led(b, 11.0, 19.5, T)
        bits.passives(b, [(7.0, -14.5), (7.0, 14.5), (19.0, -19.5), (11.0, 16.5, True)], T, bits.R1206)
    subs = check_leaves(b.subs(["mask_red"]))
    return Part(
        key="l298n", title="L298N dual H-bridge module", prefix="pcb_",
        frame="origin at the centre of the board underside; heat sink along the -x edge; motor terminals "
              "facing +y (A) and -y (B); power terminal and control header at +x",
        subs=subs, nominal=(L, L, H), nominal_src="l298n", mass_g=30.0, mass_src="[measure] typical listing",
        holes=holes,
        points={"motor_a": Point((-1.0, L / 2, T + 4.0), (0, 1, 0)), "motor_b": Point((-1.0, -L / 2, T + 4.0), (0, -1, 0)),
                "power": Point((L / 2, 9.0, T + 4.0), (1, 0, 0), "12V, GND, 5V from +y to -y [measure]")},
        dims={"board_mm": ((L, L, T), "l298n"), "height_mm": (H, "l298n"), "hole_pitch_mm": (37.0, "[measure]"),
              "hole_dia_mm": (3.0, "[measure]")},
        detail=detail)


def bts7960(detail="full"):
    """BTS7960 43 A H-bridge (IBT-2): finned aluminium heat sink underneath, the two BTS7960 on the
    board's top over thermal vias, 74HC244 buffer, power terminals at +x, 8-pin header at -x."""
    L, T = 50.0, 1.6
    hs = 28.4                                          # [measure] heat sink height, set so the total is the cited 43
    z0 = hs
    b = Bag()
    b.add("alu.sink", box(-20.0, 20.0, -21.0, 21.0, 4.0, hs))
    b.add("alu.sink", fins(-20.0, 20.0, -21.0, 21.0, 0.0, 4.0, 9, 2.0, along="x"))
    b.add("mask_red", box(-L / 2, L / 2, -L / 2, L / 2, z0, z0 + T))
    p = 40.0 / 2
    holes = [Hole(sx * p, sy * p, z0 + T, 3.0, note="[measure] 40 mm square") for sx in (1, -1) for sy in (1, -1)]
    _rings(b, holes)
    zt = z0 + T
    for sy in (1, -1):                                 # the two half bridges, TO-263-7
        b.add("chip.bts7960", cbox(2.0, sy * 9.0, zt, 10.2, 9.0, 4.4))
        b.add("gold", [cbox(2.0 + (i - 3) * 1.27, sy * (9.0 + 4.5 + 1.0), zt, 0.6, 2.0, 0.4) for i in range(7)])
    bits.screw_terminal(b, L / 2 - 4.5, 10.0, zt, 2, pitch=5.0, depth=7.6, h=10.0, facing="+x", leaf="plastic_green")  # B+ B-
    bits.screw_terminal(b, L / 2 - 4.5, -10.0, zt, 2, pitch=5.0, depth=7.6, h=10.0, facing="+x", leaf="plastic_green")  # M+ M-
    if detail == "full":
        bits.male_header(b, -L / 2 + 3.0, -8.89, 8, T + z0, z0, down=False, axis="y")   # RPWM LPWM R_EN L_EN R_IS L_IS VCC GND
        bits.chip(b, -12.0, 0.0, zt, (12.8, 7.5, 2.3), leads="two", rot=True)   # 74HC244, SOIC-20
        _ecap(b, 14.0, 0.0, zt, 10.0, 13.0)
        bits.passives(b, [(-5.0, 12.0), (-5.0, -12.0), (-6.5, 5.0, True), (-6.5, -5.0, True), (9.0, 18.0)], zt)
        bits.led(b, -18.0, 15.0, zt)
    subs = check_leaves(b.subs(["alu.sink", "mask_red"]))
    return Part(
        key="bts7960", title="BTS7960 43 A H-bridge module (IBT-2)", prefix="pcb_",
        frame="origin at the centre of the heat sink's underside (the module stands on its fins); board on "
              "top; power and motor terminals face +x, the control header is along the -x edge",
        subs=subs, nominal=(50.0, 50.0, 43.0), nominal_src="bts7960", mass_g=66.0, mass_src="bts7960 (Handsontec)",
        holes=holes,
        points={"power": Point((L / 2, 10.0, zt + 4.0), (1, 0, 0), "B+ B-"), "motor": Point((L / 2, -10.0, zt + 4.0), (1, 0, 0), "M+ M-")},
        dims={"size_mm": ((50.0, 50.0, 43.0), "bts7960"), "hole_pitch_mm": (40.0, "[measure]"),
              "heat_sink_height_mm": (hs, "[measure]")},
        detail=detail)


def tmc2209(detail="full"):
    """TMC2209 step-stick (StepStick footprint) with its stick-on heat sink, pins down."""
    W, L, T = 15.24, 20.32, 1.6
    b = Bag()
    b.add("mask_black", bits.pcb(W, L, T, r=0.3))
    for sx in (1, -1):
        if detail == "full":
            bits.male_header(b, sx * 6.35, -3.5 * 2.54, 8, T, 0.0, down=True, axis="y")
        else:
            b.add("plastic_black.header", cbox(sx * 6.35, 0.0, -2.54, 2.54, 20.32, 2.54))
    # finned aluminium heat sink on the thermal pad
    b.add("plastic_grey.pad", cbox(0.0, -1.0, T, 9.0, 9.0, 0.5))
    b.add("alu.sink", cbox(0.0, -1.0, T + 0.5, 9.0, 9.0, 1.5))
    b.add("alu.sink", fins(-4.5, 4.5, -5.5, 3.5, T + 2.0, T + 8.0, 5, 1.0, along="y"))
    if detail == "full":
        b.add("steel.pot", cylz(3.5, 7.0, T, T + 1.2, 3.0))                # Vref trimmer
        b.add("lens", cbox(3.5, 7.0, T + 1.2, 1.8, 0.4, 0.02))
        bits.passives(b, [(-3.5, 6.0), (-3.5, 8.0), (0.0, 7.5, True), (-1.5, 5.0)], T)
    subs = check_leaves(b.subs(["mask_black"]))
    return Part(
        key="tmc2209", title="TMC2209 step-stick with heat sink", prefix="pcb_",
        frame="origin at the centre of the board underside; the two 8-pin rows run along y at x = +-6.35 "
              "and point down; +y is the end with the Vref trimmer",
        subs=subs, nominal=(W, L, None), nominal_src="tmc2209", mass_g=3.0, mass_src="[measure]",
        points={"vref": Point((3.5, 7.0, T + 1.2), (0, 0, 1), "trimmer: set the current here")},
        dims={"board_mm": ((W, L, T), "tmc2209"), "row_spacing_mm": (12.7, "tmc2209"),
              "heat_sink_mm": ((9.0, 9.0, 8.0), "[measure]")},
        detail=detail)


def mp1584en(detail="full"):
    """MP1584EN mini buck module: shielded inductor, the regulator, a trimmer, four corner pads."""
    L, W, T = 22.0, 17.0, 1.0
    b = Bag()
    b.add("mask_green", bits.pcb(L, W, T, r=0.4))
    for sx in (1, -1):
        for sy in (1, -1):
            for k, v in bits.hole_ring(sx * (L / 2 - 1.8), sy * (W / 2 - 1.8), T, 1.2, 0.6).items():
                b.add(k, v)
    b.add("plastic_black.inductor", cbox(3.0, 0.0, T, 5.8, 5.8, 3.0))
    if detail == "full":
        bits.chip(b, -4.0, 2.5, T, (4.9, 3.9, 1.5), leads="two")           # MP1584EN, SOIC-8
        bits.chip(b, -4.0, -3.5, T, (4.3, 2.6, 2.1), leads="none")         # SS34 diode, SMA
        b.add("plastic_blue.pot", cbox(8.5, -5.5, T, 3.0, 3.0, 2.0))
        b.add("steel.pot", cylz(8.5, -5.5, T + 2.0, T + 2.4, 1.8))
        bits.passives(b, [(-8.5, 0.0, True), (8.5, 4.0, True), (-1.0, -6.0), (0.5, 6.0)], T, bits.R1206)
    subs = check_leaves(b.subs(["mask_green"]))
    return Part(
        key="mp1584en", title="MP1584EN mini buck module", prefix="pcb_",
        frame="origin at the centre of the board underside; x along the 22 mm side; input pads at -x, "
              "output pads at +x [measure: read the silkscreen]",
        subs=subs, nominal=(L, W, 4.0), nominal_src="mp1584en", mass_g=2.0, mass_src="[measure]",
        dims={"size_mm": ((L, W, 4.0), "mp1584en"), "thickness_mm": (T, "[measure]")},
        detail=detail)


def d24v90f5(detail="full"):
    """Pololu D24V90F5 5 V 9 A step-down regulator."""
    L, W, T = 40.6, 20.3, 1.57
    b = Bag()
    b.add("mask_green", bits.pcb(L, W, T, r=0.3))
    holes = [Hole(sx * (L / 2 - 2.5), sy * (W / 2 - 2.5), T, 2.18, note="Pololu drawing") for sx in (1, -1) for sy in (1, -1)]
    _rings(b, holes, 0.5)
    for sx in (1, -1):
        for dx in (0.0, 2.54):
            bits.pads(b, sx * (L / 2 - 2.5 - dx), -2.54, 3, T, axis="y", d=1.02, ring=0.45)
    top = 6.1
    for x in (-8.5, 9.0):
        b.add("plastic_black.inductor", cbox(x, 2.5, T, 7.3, 7.3, 4.0))
    for x in (-15.5, 2.0):
        b.add("plastic_black.cap", cbox(x, -5.5, T, 6.6, 6.6, 0.6))
        b.add("shield.cap", cylz(x, -5.5, T + 0.6, T + top, 6.3))
    if detail == "full":
        bits.chip(b, 0.0, 5.0, T, (3.0, 3.0, 0.9), leads="none")
        for x in (-4.0, 14.0):
            bits.chip(b, x, -5.5, T, (5.0, 6.0, 1.0), leads="none")
        bits.passives(b, [(-4.5, 1.0, True), (-12.5, 7.5), (13.0, 7.5), (5.5, -2.0), (-1.0, -9.3)], T)
    subs = check_leaves(b.subs(["mask_green"]))
    return Part(
        key="d24v90f5", title="Pololu D24V90F5 step-down regulator (5 V, 9 A)", prefix="pcb_",
        frame="origin at the centre of the board underside; x along the 40.6 mm side; connection pads in "
              "the two short ends; parts up",
        subs=subs, nominal=(L, W, T + top), nominal_src="d24v90f5", mass_g=5.0, mass_src="[measure]",
        holes=holes,
        dims={"board_mm": ((L, W, T), "d24v90f5"), "hole_pattern_mm": ((35.6, 15.2), "d24v90f5"),
              "parts_height_mm": (top, "d24v90f5")},
        detail=detail)
