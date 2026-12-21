# Olivaw makerkit file. Do not edit it in a project: change it in olivaw-makerkit and run `kit apply`.
"""Detailed reference models of the bought parts Olivaw robots use, for assemblies and manuals.

    from olivaw_parts import get, loc
    esp = get("esp32_devkit_v1")                 # a Part: subs, envelope, holes, points, mass_g
    robot.add(esp.assembly("pcb_esp32_1"), loc=loc(x, y, z, rz=90))

docs/cad-parts.md in olivaw-makerkit is the catalogue; SOURCES.md lists where every number is from.
"""
from importlib import import_module

from .core import Hole, Part, Point, loc  # noqa: F401
from .palette import FINISHES, finish_of  # noqa: F401

# key -> (module, function)
REGISTRY = {
    "esp32_devkit_v1": ("boards_esp32", "esp32_devkit_v1"),
    "esp32_s2_mini": ("boards_esp32", "esp32_s2_mini"),
    "esp32_s3_supermini": ("boards_esp32", "esp32_s3_supermini"),
    "gy6500": ("boards_sensors", "gy6500"),
    "gy91": ("boards_sensors", "gy91"),
    "pca9685": ("boards_sensors", "pca9685"),
    "ssd1306_096": ("boards_sensors", "ssd1306_096"),
    "l298n": ("boards_power", "l298n"),
    "bts7960": ("boards_power", "bts7960"),
    "tmc2209": ("boards_power", "tmc2209"),
    "mp1584en": ("boards_power", "mp1584en"),
    "d24v90f5": ("boards_power", "d24v90f5"),
    "lipo_1s_ph": ("batteries", "lipo_1s_ph"),
    "lipo_2s_1200": ("batteries", "lipo_2s_1200"),
    "lipo_3s_2200": ("batteries", "lipo_3s_2200"),
    "lipo_3s_3300": ("batteries", "lipo_3s_3300"),
    "xt60_male": ("connectors", "xt60_male"),
    "xt60_female": ("connectors", "xt60_female"),
    "jst_ph2": ("connectors", "jst_ph2"),
    "molex_mx125": ("connectors", "molex_mx125"),
    "rocker_switch": ("connectors", "rocker_switch"),
    "tt_motor": ("motors", "tt_motor"),
    "jga25_370": ("motors", "jga25_370"),
    "nema17": ("motors", "nema17"),
    "coreless_8520": ("motors", "coreless_8520"),
    "prop_8520_a": ("motors", "prop_8520_a"),
    "prop_8520_b": ("motors", "prop_8520_b"),
    "mg90s": ("servos", "mg90s"),
    "sts3215": ("servos", "sts3215"),
    "rplidar_c1": ("vision", "rplidar_c1"),
    "astra_pro": ("vision", "astra_pro"),
    "jetson_nano": ("compute", "jetson_nano"),
    "bearing_623zz": ("hardware", "bearing_623zz"),
    "bearing_627zz": ("hardware", "bearing_627zz"),
    "m3_insert": ("hardware", "m3_insert"),
}


def names():
    return list(REGISTRY)


def get(key, **options):
    """Build a part by its key. Options are the builder's own (detail="simple", usb="c" ...)."""
    mod, fn = REGISTRY[key]
    return getattr(import_module(f".{mod}", __name__), fn)(**options)
