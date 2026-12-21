# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Finishes: what a sub-component is made of, and the colour the manual draws it in.

A sub-component of a bought part is named after its finish: `pcb_esp32_1/shield`,
`pcb_esp32_1/mask_black`, or with a detail after a dot, `pcb_esp32_1/plastic_black.header`.
The manual keeps a copy of this table in kit/manual/tools/kit_colors.py; a test checks they match.

Weight is how the manual outlines it: "body" parts get the full outline, "detail" parts
(pins, small chips, labels, wires) a thin one, so a board does not turn into a black smudge.
"""

# finish -> (colour, weight)
FINISHES = {
    # solder mask
    "mask_black": ("#23282e", "body"),
    "mask_blue": ("#1f5aa6", "body"),
    "mask_green": ("#24703f", "body"),
    "mask_red": ("#b3282f", "body"),
    "mask_purple": ("#55308f", "body"),
    # metal
    "shield": ("#c3c9cf", "body"),          # tin-plated can on a radio module
    "alu": ("#b7c0c8", "body"),             # bare aluminium: heat sinks, lidar base ring
    "alu_black": ("#30353b", "body"),       # black anodised aluminium
    "steel": ("#9ea7b0", "body"),           # shafts, motor cans, bearing rings
    "steel_dark": ("#5d666f", "body"),      # blackened steel: stepper end caps, screws
    "brass": ("#c99d3a", "body"),           # heat-set inserts
    "gold": ("#d9b445", "detail"),          # header pins, plated contacts
    "copper": ("#c47a3f", "detail"),
    # plastic
    "plastic_black": ("#2b2f34", "body"),
    "plastic_grey": ("#7d868f", "body"),
    "plastic_white": ("#ebe8df", "body"),
    "plastic_ivory": ("#e2d9bf", "body"),   # JST and Molex housings
    "plastic_yellow": ("#e7b324", "body"),  # XT60
    "plastic_blue": ("#2f6fb5", "body"),    # screw terminals, servo cases
    "plastic_red": ("#c23b30", "body"),
    "plastic_green": ("#2f8c55", "body"),
    "rubber": ("#33373c", "body"),
    # parts on a board
    "chip": ("#2e3237", "detail"),          # IC packages
    "smd": ("#a8875a", "detail"),           # resistors, ceramic capacitors
    "led": ("#e8473b", "detail"),
    "screen": ("#141a23", "body"),          # OLED glass, display window
    "lens": ("#0e1114", "detail"),
    "label": ("#f1f1ec", "detail"),         # printed stickers and labels
    # batteries and wires
    "wrap_black": ("#2d3238", "body"),
    "wrap_blue": ("#2c5d9e", "body"),
    "wrap_grey": ("#8d959c", "body"),
    "wrap_orange": ("#e07b2a", "body"),
    "lead_red": ("#c9302c", "detail"),
    "lead_black": ("#26292d", "detail"),
    "wire_white": ("#e9e9e4", "detail"),
    "wire_yellow": ("#e6c229", "detail"),
    "wire_orange": ("#e8862e", "detail"),
    "wire_brown": ("#7b4a2b", "detail"),
    "wire_red": ("#c9302c", "detail"),
    "wire_black": ("#26292d", "detail"),
    # propellers
    "prop_black": ("#2a2d31", "body"),
    "prop_red": ("#cf3a33", "body"),
}


def finish_of(leaf):
    """The finish key of a sub-component name: the text before the first dot."""
    return leaf.split(".", 1)[0]


def rgb(hexc):
    h = hexc.lstrip("#")
    return tuple(int(h[i:i + 2], 16) / 255 for i in (0, 2, 4))
