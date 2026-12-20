"""Pictures for the cover, the map, the parts pages and the board. The 2D drawings (circuit, layout,
soldering moves) are made by hardware/schematics/*.py and only copied here."""
import os
import shutil

from scene import shot

BOARD = "pcb_frame_1 pcb_foot_*"
SMALL = "blk_cap_* blk_bat_plug blk_motor_plug_* pcb_imu"
HEADERS = "blk_header_*"
DEVKIT = "pcb_devkit blk_pins_* blk_radio_module blk_usb"
MOTORS = "ref_motor_[1-4] ref_shaft_[1-4] ref_ring_[1-4]"
PROPS = "ref_prop_[1-4]"
DRONE = " ".join([BOARD, SMALL, HEADERS, DEVKIT, MOTORS, PROPS, "bat_pack"])
NOPROPS = " ".join([BOARD, SMALL, HEADERS, DEVKIT, MOTORS, "bat_pack"])
UP1 = "rig_upright_1 brg_623_1 ins_base_[12]"
UP2 = "rig_upright_2 brg_623_2 ins_base_[34]"
CRADLE = "rig_cradle_1 rig_pad_1 ins_axle_* ins_ballast scr16_ballast"
RIG = "rig_base_1 scr8_base_* scr12_axle_* " + UP1 + " " + UP2 + " " + CRADLE
JIG = "solder_jig_1 pcb_bare_1"
VIEW = (0.75, -1.3, 0.9)
DRAWINGS = ("01-power", "01b-battery-divider", "02-motor-channel", "03-devkit-imu", "04-motor-layout", "05-board-by-function",
            "06-two-pad-part", "07-joints", "08-polarity", "09-three-leads", "10-find-the-pads",
            "t-a1-tapes", "t-b1-resistor", "t-b2-capacitor", "t-b3-diode", "t-b4-bridge", "t-b5-led", "t-d1-battery",
            "t-d2-power", "t-e2-flag")

THUMBS = {  # name -> (pattern, view)
    "board": (BOARD, (0.6, -1.2, 1.3)), "devkit": (DEVKIT, (0.7, -1.3, 1.0)), "imu": ("pcb_imu", (0.7, -1.3, 1.1)),
    "motor": ("ref_motor_1 ref_shaft_1", (1, -1.3, 0.5)),
    "prop": ("ref_prop_2", (0.4, -1.0, 1.4)), "battery": ("bat_pack", (0.8, -1.3, 1.0)),
    "jig": ("solder_jig_1", (0.6, -1.2, 1.3)), "guard": ("guard_1", (0.6, -1.2, 1.3)), "rig_base": ("rig_base_1", (0.8, -1.3, 1.1)),
    "rig_upright": ("rig_upright_2", (1.3, -0.9, 0.6)), "rig_cradle": ("rig_cradle_1", (0.7, -1.3, 1.0)),
    "rig_pad": ("rig_pad_1", (0.7, -1.3, 1.2)), "brg_623": ("brg_623_1", (1.3, -0.8, 0.5)), "strap": ("stp_strap", (1.2, -1.0, 0.5)),
}


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")  # noqa: E731
    for name in DRAWINGS:
        shutil.copy(os.path.join(root, "hardware", "schematics", name + ".png"), o(name))
    shot(P, o("hero"), old=DRONE, pale=False, view=(0.7, -1.2, 0.95), size=(1700, 1150))
    shot(P, o("map"), pale=False, view=(0.9, -1.2, 0.9), size=(1700, 1350), new=[
        (RIG + " stp_strap", (0, 0, 0)), (JIG, (0, 0, 0)), (NOPROPS + " guard_1", (0, 0, 0)),
        (PROPS, (0, 0, 55), (0, 0, 0), "none")],
        labels=[("A B  solder the board, in its jig", (50, 290, 4), (60, -150)), ("C D E  checks, power, motors", (-48, -48, 125), (-330, -40)),
                ("F  propellers and bumper, last", (42, 42, 191), (240, -90)),
                ("G  the tether rig", (99, -35, 4), (140, 80))], lsize=36)
    for name, (pat, view) in THUMBS.items():
        shot(P, o("part-" + name), old=pat, pale=False, view=view, size=(700, 600))
    # A2: the bare board into the jig
    v = (0.6, -1.2, 1.1)
    shot(P, o("a2"), old="solder_jig_1", view=v, size=(1500, 950), new=[("pcb_bare_1", (0, 0, 40))],
         labels=[("the board, print side up", (0, 240, 44), (220, -60)), ("soldering jig", (56, 190, 2), (150, 50))])
    # B6: the two electrolytic capacitors
    shot(P, o("b6"), old=BOARD, view=(0.35, -1.2, 1.2), size=(1500, 950), new=[("blk_cap_*", (0, 0, 30), (0, 0, 0), "each")],
         labels=[("C10, C11: minus to ground", (-18, 12, 146), (260, -40)), ("FRONT", (50, 0, 110), (110, 10))])
    # B7: connectors
    v = (0.35, -1.2, 1.2)
    shot(P, o("b7"), old=BOARD + " blk_cap_* pcb_imu", view=v, size=(1500, 1000), new=[
        ("blk_bat_plug", (0, 0, 30)), ("blk_motor_plug_*", (0, 0, 30), (0, 0, 0), "each")],
        labels=[("battery plug U2, at the tail", (-20, -8, 146), (-300, -70)),
                ("4 motor plugs U3 .. U6", (19, -19, 144), (300, -60)), ("FRONT", (50, 0, 110), (110, 10))])
    # B8: sensor module
    shot(P, o("b8"), old=BOARD + " blk_cap_* blk_bat_plug blk_motor_plug_*", view=v, size=(1500, 1000),
         new=[("pcb_imu", (0, 0, 32))], labels=[("MPU-6500 module: flat, square to the board", (0, 0, 144), (250, -50))])
    # B9: headers, held by the DevKit
    shot(P, o("b9"), old=BOARD + " " + SMALL, view=v, size=(1500, 1050), new=[("blk_header_*", (0, 0, 26), (0, 0, 0), "each")],
         labels=[("H1", (0, 12.5, 142), (200, -40)), ("H2", (0, -12.5, 142), (-230, 40)),
                 ("the sensor module ends up under the DevKit", (0, 0, 113), (290, 110))])
    # D3: the DevKit
    shot(P, o("d3"), old=BOARD + " " + SMALL + " " + HEADERS, view=(-0.55, -1.2, 0.9), size=(1500, 1050),
         new=[(DEVKIT, (0, 0, 34))],
         labels=[("USB connector: over the battery plug, at the TAIL", (-24, 0, 160), (-330, 60)),
                 ("antenna end: the FRONT", (26, 0, 160), (260, 40)), ("battery plug U2", (-20, -8, 116), (-200, 90))])
