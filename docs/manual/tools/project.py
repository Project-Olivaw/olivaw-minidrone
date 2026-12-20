"""What this manual is about. Everything project-specific that the shared tools need lives here."""
NAME = "Olivaw Minidrone"
SUBTITLE = "Soldering and assembling the XW_Z1 ESP32 mini drone kit, with our own Rust firmware in mind"
SUMMARY = ("A solder-it-yourself ESP32 mini drone kit (the circuit board is the frame, four 8520 brushed motors): "
           "how to solder its 40 small parts, check the board with a multimeter before any power, and put the drone together. "
           "Optional printed parts: a soldering jig, a bumper and a one-axis tether rig. "
           "Reverse engineered, designed and simulated. Not built yet: every picture is a drawing, not a photograph.")
AUTHOR = "Juan Manuel Young Hoyos"
HANDLE = "@Youngermaster"
VERSION = "0.1"
PLACE_DATE = "Medellín, December 2026"
REPO = "https://github.com/Project-Olivaw/olivaw-minidrone"
KEYWORDS = "quadcopter, ESP32, SMD soldering, 0603, flight controller, Rust, reverse engineering, tether rig"
PDF = "olivaw-minidrone-assembly-manual.pdf"
STEP = "hardware/cad/olivaw-minidrone-assembly.step"          # from the repository root

# (label, link, what is there): cover, About page, top of the Markdown manual
LINKS = [
    ("This robot", REPO, "This robot: the reverse-engineering record, schematics, firmware, simulator, apps, this manual"),
    ("Project Olivaw", "https://github.com/Project-Olivaw", "Everything else in Project Olivaw"),
]
FACTS = [("Kit", "1 board, 40 small parts, 5 connectors, 2 headers, 1 sensor module, 1 DevKit, 4 motors"),
         ("Printed", "optional: jig, bumper, tether rig (5 pieces, 2 bearings, 7 screws, 7 inserts)"),
         ("Status", "Reverse engineered, designed and simulated. Not built yet.")]

CONTENT_MODULES = ["content_a", "content_b", "content_c"]
SHOT_MODULES = ["shots_a", "shots_b"]

# part-name prefix -> colour, first match wins. Screws, inserts and bearings are coloured by the kit.
COLORS = [
    ("guard", "#f28c28"), ("solder_jig", "#8d99a6"), ("rig_base", "#6f7c89"), ("rig_upright", "#8d99a6"),
    ("rig_cradle", "#3b4652"), ("rig_pad", "#22272c"),
    ("pcb_frame", "#1d3557"), ("pcb_bare", "#1d3557"), ("pcb_foot", "#1d3557"), ("pcb_devkit", "#22272c"),
    ("pcb_imu", "#5a3e8c"), ("blk_radio", "#c9ced3"), ("blk_usb", "#c9ced3"), ("blk_cap", "#b9c0c7"),
    ("blk_header", "#22272c"), ("blk_pins", "#d4af37"), ("blk_", "#f4f1e8"),
    ("bat_", "#3a66c4"), ("ref_motor", "#b9c0c7"), ("ref_ring", "#22272c"), ("ref_shaft", "#fbfbfb"),
    ("ref_prop_1", "#e8622a"), ("ref_prop_3", "#e8622a"), ("ref_prop", "#1b7f6b"), ("stp_", "#35b6c9"),
]


def extra_parts(parts):
    """The STEP file carries everything."""
    return {}
