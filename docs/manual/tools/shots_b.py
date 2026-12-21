"""Pictures for the motors, propellers, battery, bumper and the tether rig."""
import os

from scene import shot
from shots_a import BOARD, CRADLE, DEVKIT, HEADERS, MOTORS, NOPROPS, PROPS, SMALL, UP1, UP2

BUILT = " ".join([BOARD, SMALL, HEADERS, DEVKIT])


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")  # noqa: E731
    v = (0.6, -1.2, 1.0)
    # E1: motors and rubber rings
    shot(P, o("e1"), old=BUILT, view=v, size=(1500, 1050), new=[
        ("ref_ring_[1-4]", (0, 0, 22), (0, 0, 0), "none"), ("ref_motor_[1-4]/*", (0, 0, 48), (0, 0, 0), "each")],
        labels=[("M1 front right: black and white", (42, -42, 178), (330, 150)), ("M2 rear right: red and blue", (-42, -42, 178), (-120, 110)),
                ("M3 rear left: black and white", (-42, 42, 178), (-250, -30)), ("M4 front left: red and blue", (42, 42, 178), (150, -70)),
                ("rubber ring", (42, -42, 132), (230, 200))], lsize=32)
    # F1: propellers
    shot(P, o("f1"), old=BUILT + " " + MOTORS + " bat_pack/*", view=(0.5, -1.2, 1.25), size=(1500, 1100),
         new=[(PROPS, (0, 0, 34), (0, 0, 0), "each")],
         labels=[("B", (42, -42, 170), (150, 40)), ("A", (-42, -42, 170), (-150, 60)), ("B", (-42, 42, 170), (-150, -40)),
                 ("A", (42, 42, 170), (150, -50)), ("FRONT", (56, 0, 110), (120, 30))], lsize=44)
    # F2: battery, seen from below
    shot(P, o("f2"), old=BUILT + " " + MOTORS, view=(-0.5, -1.2, -0.8), size=(1500, 1000), new=[("bat_pack/*", (0, 0, -36))],
         labels=[("battery, under the board", (0, 0, 60), (220, 60)), ("lead to the plug at the tail", (-22, -8, 108), (-230, 60))])
    # F3: the bumper
    shot(P, o("f3"), old=NOPROPS, view=v, size=(1500, 1050), new=[("guard_1", (0, 0, 46))],
         labels=[("bumper: one clip per motor", (0, -84, 172), (240, 60))])
    # G: the tether rig
    shot(P, o("g1"), old="rig_upright_2", view=(1.2, -1.0, 0.45), size=(1100, 900),
         new=[("ins_base_[34]/*", (0, 0, -22), (0, 0, 0), "each"), ("brg_623_2/*", (24, 0, 0))],
         labels=[("2 inserts, from below", (-92, 0, -14), (150, 40)), ("623 bearing", (-70, 0, 110), (130, -50))], lsize=44)
    shot(P, o("g2"), old="rig_cradle_1", view=(0.9, -1.2, -0.55), size=(1500, 900), new=[
        ("ins_axle_1/*", (24, 0, 0)), ("ins_axle_2/*", (-24, 0, 0)), ("ins_ballast/*", (0, 0, -22)), ("rig_pad_1", (0, 0, 30))],
        labels=[("axle insert", (112, 0, 110), (90, -60)), ("axle insert", (-112, 0, 110), (-90, -60)),
                ("ballast insert, underside", (32, 0, 70), (60, 90)), ("TPU pad", (0, 0, 130), (-160, -60))])
    shot(P, o("g3"), old="rig_base_1 " + UP1 + " " + UP2, view=(0.75, -1.3, 0.7), size=(1500, 1050), new=[
        ("scr8_base_*", (0, 0, -30), (0, 0, 0), "each"), (CRADLE, (0, 0, 0)),
        ("scr12_axle_1", (30, 0, 0)), ("scr12_axle_2", (-30, 0, 0))],
        labels=[("M3 x 12 axle, through the bearing", (128, 0, 110), (-40, -90)), ("4 x M3 x 8, from below", (92, -15, -30), (160, 40)),
                ("cradle", (0, -30, 100), (-60, 120))])
    shot(P, o("g4"), old="rig_base_1 scr8_base_* scr12_axle_* " + UP1 + " " + UP2 + " " + CRADLE, view=(0.75, -1.3, 0.8),
         size=(1500, 1150), new=[(NOPROPS + " guard_1", (0, 0, 60)), ("stp_strap", (0, 0, 0))],
         labels=[("strap over the board, clear of every part", (-6, -26, 120), (-250, 130)), ("NO propellers yet", (42, -42, 195), (230, -20))])
