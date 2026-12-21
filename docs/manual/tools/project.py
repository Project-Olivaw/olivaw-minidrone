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

# part-name prefix -> colour, first match wins. Screws, inserts and bearings are coloured by the kit, and the
# bought parts from the CAD parts library (motors, propellers, DevKit, IMU, battery) by their own finishes.
# Printed parts in the brand's colours (olivaw-makerkit docs/brand.md): white body, red bumper as the one
# accent, black TPU pad. The board's real solder-mask colour is [measure]: drawn blue so it reads apart
# from the black DevKit.
COLORS = [
    ("guard", "print_red"), ("fit_test", "print_red"), ("solder_jig", "print_white"), ("rig_base", "print_white"),
    ("rig_upright", "print_white"), ("rig_cradle", "print_white"), ("rig_pad", "tpu_black"),
    ("pcb_frame", "mask_blue"), ("pcb_bare", "mask_blue"), ("pcb_foot", "mask_blue"),
    ("blk_cap", "alu"), ("blk_header", "plastic_black"), ("blk_", "plastic_ivory"),
    ("ref_ring", "rubber"), ("stp_", "print_iceblue"),
    ("ref_motor_2/wire_white", "plastic_blue"), ("ref_motor_4/wire_white", "plastic_blue"),   # red and blue leads
]


def extra_parts(parts):
    """The STEP file carries everything."""
    return {}
