"""The Olivaw Minidrone's CAD, in code. Reads ../params.toml and writes the assembly STEP, one STEP
and one STL per printed part, and CAD_REPORT.md. Run ./cad.sh.

Printed: the propeller bumper (`guard`), the soldering jig (`solder_jig`), the tether rig
(`rig_base`, `rig_upright` x 2, `rig_cradle`, `rig_pad`) and a fit test piece. The drone itself is a
reference model, so the manual can draw it; it is a kit, not our design. The bought parts the makerkit's
parts library has (motors, propellers, DevKit, IMU module, battery, its header, bearings, inserts) come
from `olivaw_parts` (parts_lib.py); the board and the rest are plain bodies (parts_ref.py).
Component names carry the prefixes the manual colours by: ref_ (motors, rings, propellers, plugs),
pcb_, blk_, bat_, brg_, scr8_ / scr12_ / scr16_ (M3 screws by length), ins_, stp_.
"""
import sys

import cadquery as cq

import parts_guard
import parts_jig
import parts_lib
import parts_ref
import parts_rig
from cadlib import (BODY_Z, GU, H, HERE, JG, P, PROP_R, PT, RG, RING_R_IN, Z_STACK_TOP, pcb_outline, roll, to_world,
                    volume_cm3)

DENSITY_G_CM3 = {"PETG": 1.27, "PLA": 1.24, "TPU": 1.21}
TOL_MM3 = 1.0
JIG_AT = (0.0, 240.0, 0.0)          # where the jig and a bare board sit in the assembly: beside the rig
# Spools from roadmap/hardware-pool.md, in the brand's colours (olivaw-makerkit docs/brand.md): white body,
# red for the one accent (the bumper is PETG, and the red spool is PETG), black TPU for what gives.
SPOOL = {"PETG white": "white ELEGOO Rapid PETG", "PETG red": "red ELEGOO PETG", "TPU black": "black TPU 95A"}

# name -> (solid in the assembly frame, material, turn to print orientation as (axis, degrees) or None, note, spool)
PRINTED = {
    "guard": (to_world(parts_guard.guard()), GU["material"], ((1, 0, 0), 180), "flat face down, no supports, 2 perimeters",
              "PETG red"),
    "solder_jig": (parts_jig.jig().translate(JIG_AT), "PETG", None, "flat; measure the real board first", "PETG white"),
    "rig_base": (parts_rig.base(), "PETG", None, "flat", "PETG white"),
    "rig_upright": (parts_rig.upright(), "PETG", ((0, 1, 0), 90), "outer face down; print two", "PETG white"),
    "rig_cradle": (parts_rig.cradle(), "PETG", None, "flat on the underside of the spine, no supports", "PETG white"),
    "rig_pad": (parts_rig.pad(), "TPU", None, "flat", "TPU black"),
    "fit_test": (parts_guard.fit_test(), "PETG", None, "print first, in the bumper's filament", "PETG red"),
}
# instance -> (printed part, solid as placed); fit_test is not in the assembly
PLACED = {
    "guard_1": ("guard", PRINTED["guard"][0]),
    "solder_jig_1": ("solder_jig", PRINTED["solder_jig"][0]),
    "rig_base_1": ("rig_base", PRINTED["rig_base"][0]),
    "rig_upright_1": ("rig_upright", parts_rig.placed_upright(1)),
    "rig_upright_2": ("rig_upright", parts_rig.placed_upright(-1)),
    "rig_cradle_1": ("rig_cradle", PRINTED["rig_cradle"][0]),
    "rig_pad_1": ("rig_pad", PRINTED["rig_pad"][0]),
}
DRONE_BODY = parts_ref.drone_bodies()
DRONE = {k: to_world(v) for k, v in DRONE_BODY.items()}
HARDWARE = parts_ref.rig_hardware()
LIBRARY = parts_ref.library_world()         # the library parts, for the STEP file with named sub-components
# a second, bare board lying in the jig, as it does while it is soldered
BARE = {"pcb_bare_1": parts_ref.pcb_frame().translate((JIG_AT[0], JIG_AT[1], JG["floor_mm"] - pcb_outline().val().BoundingBox().zmin))}
BOUGHT = {**DRONE, **HARDWARE, **BARE}
MOVING = ["guard_1", "rig_cradle_1", "rig_pad_1", *DRONE, "ins_ballast", "scr16_ballast", "stp_strap", "ins_axle_1", "ins_axle_2"]
FIXED = ["rig_base_1", "rig_upright_1", "rig_upright_2"]
# pairs that touch on purpose: a part seated in its pocket
ALLOWED = [("guard_1", "ref_motor_"), ("rig_upright_", "brg_623_"), ("rig_cradle_1", "stp_strap"), ("rig_pad_1", "stp_strap")]
SKIP_PREFIX = ("scr", "ins_")       # fasteners sit inside their holes
STACK = ("pcb_devkit", "blk_header_left", "blk_header_right")


def common(a, b):
    return a.val().intersect(b.val()).Volume()


def allowed(a, b):
    return any((a.startswith(x) and b.startswith(y)) or (b.startswith(x) and a.startswith(y)) for x, y in ALLOWED)


def mass_g(name):
    """Mass of a placed instance: CAD volume for printed parts, params.toml for the drone's own parts."""
    if name in PLACED:
        part = PLACED[name][0]
        return volume_cm3(PRINTED[part][0]) * DENSITY_G_CM3[PRINTED[part][1]]
    m, mo = P["mass"], P["motors"]
    table = {"pcb_frame_1": m["pcb_g"], "pcb_devkit": m["devkit_g"], "bat_pack": P["battery"]["mass_g"],
             "ref_motor_": mo["mass_g"], "pcb_foot_": mo["mount_mass_g"], "ref_prop_": P["props"]["mass_g"]}
    return next((v for k, v in table.items() if name.startswith(k)), 0.0)


def checks():
    problems, notes = [], []
    all_parts = {**{k: v[1] for k, v in PLACED.items()}, **BOUGHT}
    names = [n for n in all_parts if not n.startswith(SKIP_PREFIX)]
    worst = 0.0
    for i, a in enumerate(names):
        for b in names[i + 1:]:
            if (a in BOUGHT and b in BOUGHT) or allowed(a, b):
                continue
            v = common(all_parts[a], all_parts[b])
            worst = max(worst, v)
            if v > TOL_MM3:
                problems.append(f"{a} and {b} intersect: {v:.1f} mm3")
    notes.append(f"No two parts intersect in the level pose (largest common volume {worst:.2f} mm3, limit {TOL_MM3} mm3; "
                 "seated parts excluded by name: motors in clips, bearings in seats, fasteners in holes, the strap).")
    stop = RG["stop_angle_deg"]
    low = 1e9
    for ang in (stop, -stop):
        for m in MOVING:
            moved = roll(all_parts[m], ang)
            low = min(low, moved.val().BoundingBox().zmin)
            for f in FIXED:
                v = common(moved, all_parts[f])
                if v > TOL_MM3:
                    problems.append(f"at roll {ang:+.0f} deg {m} hits {f}: {v:.1f} mm3")
    notes.append(f"Rolled to the stops (+{stop:.0f} and -{stop:.0f} deg) nothing that moves touches the base or the uprights; "
                 f"the lowest point stays {low - RG['base_size_mm'][2]:.1f} mm above the base.")
    discs = {k: to_world(v) for k, v in parts_ref.prop_discs().items()}
    for k, d in discs.items():
        for n in ("guard_1", "rig_cradle_1", "rig_upright_1", "rig_upright_2", "stp_strap", *STACK):
            if common(d, all_parts[n]) > TOL_MM3:
                problems.append(f"the propeller disc {k} cuts {n}")
    notes.append(f"Each propeller disc ({PROP_R * 2:.0f} mm) turns clear of the bumper ({RING_R_IN - PROP_R:.1f} mm radial gap), "
                 "the rig, the strap and the DevKit.")
    disc_low = P["props"]["hub_above_pcb_mm"] - P["props"]["thickness_mm"] / 2
    top = max(Z_STACK_TOP, all_parts["pcb_devkit"].val().BoundingBox().zmax - BODY_Z)    # params or the library model
    notes.append(f"Seen from above the propeller discs and the bumper rings pass OVER the DevKit. In this model the blades "
                 f"are {disc_low - top:.1f} mm above its highest point and the bumper "
                 f"{parts_guard.Z_RING0 - top:.1f} mm. Both depend on `[motors] can_top_above_pcb_mm` and "
                 "`[devkit] standoff_mm`, which are [measure]: turn every propeller by hand before the first spin.")
    if disc_low - top < 1.0 or parts_guard.Z_RING0 - top < 0.2:
        problems.append("the propellers or the bumper are too close to the top of the DevKit")
    for name, (solid, _, turn, _, _) in PRINTED.items():
        flat = solid.rotate((0, 0, 0), turn[0], turn[1]) if turn else solid
        bb = flat.val().BoundingBox()
        if max(bb.xlen, bb.ylen) > PT["bed_mm"]:
            problems.append(f"{name} does not fit the bed: {bb.xlen:.0f} x {bb.ylen:.0f} mm")
    notes.append(f"Every printed part fits a {PT['bed_mm']:.0f} x {PT['bed_mm']:.0f} mm bed in its print orientation.")
    if not parts_guard.insert_boss_ok():
        problems.append("insert boss is less than twice the insert diameter")
    proud = all_parts["pcb_bare_1"].val().BoundingBox().zmax - all_parts["solder_jig_1"].val().BoundingBox().zmax
    notes.append(f"The bare board lies in the jig pocket with {JG['clearance_mm']} mm around it and stands {proud:.1f} mm proud "
                 "of the tray, so tweezers and the iron reach every pad. The pocket follows `[frame]`, which is [measure].")
    if proud < 0.2:
        problems.append("the board does not stand proud of the jig")
    return problems, notes


def balance():
    """Mass and centre of mass of the drone alone and of what rolls on the rig; the cradle's roll inertia."""
    all_parts = {**{k: v[1] for k, v in PLACED.items()}, **BOUGHT}

    def centre(names):
        total = mx = my = mz = 0.0
        for n in names:
            m = mass_g(n)
            c = all_parts[n].val().Center()
            total, mx, my, mz = total + m, mx + m * c.x, my + m * c.y, mz + m * c.z
        return total, mx / total, my / total, mz / total - BODY_Z
    ixx = 0.0
    for n in ("rig_cradle_1", "rig_pad_1"):
        s = all_parts[n].val()
        rho = DENSITY_G_CM3[PRINTED[PLACED[n][0]][1]] * 1e-6
        inertia = cq.Shape.matrixOfInertia(s)                           # about the centre of mass, unit density, mm5
        c = s.Center()
        ixx += rho * (inertia[0][0] + s.Volume() * (c.y ** 2 + (c.z - H) ** 2)) * 1e-6
    return centre(list(DRONE)), centre(MOVING), ixx


def main():
    report = ["# CAD report", "", "Generated by `build.py` from `hardware/params.toml`. Do not edit.", "",
              "Nothing here was printed or measured. Masses are CAD volume times filament density, as solid.",
              "The drone in the assembly is a reference model of a kit whose dimensions are still `[measure]`.", "",
              "| Part | Qty | Size as printed (mm) | Volume (cm3) | Mass, solid (g) | Spool | Print |",
              "| --- | --- | --- | --- | --- | --- | --- |"]
    (HERE / "step").mkdir(exist_ok=True)
    (HERE / "stl").mkdir(exist_ok=True)
    qty = {"rig_upright": 2}
    for name, (solid, material, turn, note, spool) in PRINTED.items():
        flat = solid.rotate((0, 0, 0), turn[0], turn[1]) if turn else solid
        bb = flat.val().BoundingBox()
        vol = volume_cm3(solid)
        report.append(f"| {name} | {qty.get(name, 1)} | {bb.xlen:.1f} x {bb.ylen:.1f} x {bb.zlen:.1f} | {vol:.2f} | "
                      f"{vol * DENSITY_G_CM3[material]:.1f} | {SPOOL[spool]} | {note} |")
        cq.exporters.export(solid, str(HERE / "step" / f"{name}.step"))
        c = bb.center
        cq.exporters.export(flat.translate((-c.x, -c.y, -bb.zmin)), str(HERE / "stl" / f"{name}.stl"))
    asm = cq.Assembly(name=P["robot"]["slug"])
    for inst, (_, solid) in PLACED.items():
        asm.add(solid, name=inst)
    for inst, solid in BOUGHT.items():
        if inst in LIBRARY:
            part, at = LIBRARY[inst]
            asm.add(part.assembly(inst, at))
        else:
            asm.add(solid, name=inst)
    asm.save(str(HERE / f"{P['robot']['slug']}-assembly.step"))

    problems, notes = checks()
    (drone_g, dx, dy, dz), (total, _, cy, cz), ixx = balance()
    guard_g = volume_cm3(PRINTED["guard"][0]) * DENSITY_G_CM3[GU["material"]]
    if abs(guard_g - P["mass"]["guard_g"]) > 0.2 * P["mass"]["guard_g"]:
        problems.append(f"guard mass is {guard_g:.1f} g but params.toml [mass] guard_g says {P['mass']['guard_g']}")
    if abs(ixx - RG["cradle_ixx_kg_m2"]) > 0.1 * RG["cradle_ixx_kg_m2"]:
        problems.append(f"cradle Ixx is {ixx:.2e} kg m2 but params.toml [rig] cradle_ixx_kg_m2 says {RG['cradle_ixx_kg_m2']:.2e}")
    report += ["", "## Checks", ""] + [f"- PROBLEM: {p}" for p in problems] + [f"- {n}" for n in notes]
    report += ["", "## Mass and balance", "",
               f"- The drone model alone (board, DevKit, battery, motors, mounts, propellers): {drone_g:.1f} g with the estimated "
               f"masses in `params.toml`; centre of mass {dx:+.1f} mm in x, {dy:+.1f} mm in y, {dz:+.1f} mm above the top face "
               "of the board. `[mass] cg_above_pcb_mm` is what the simulator and the rig use: balance the real drone and correct it.",
               f"- The bumper: {guard_g:.1f} g (`[mass] guard_g`).",
               f"- What rolls on the rig (drone model, bumper, cradle, pad, strap): {total:.1f} g. Its centre of mass sits "
               f"{cz - P['mass']['cg_above_pcb_mm']:+.1f} mm from the pivot in z and {cy:+.1f} mm in y. Below the pivot it hangs "
               "level by itself; the ballast screw under the spine trims it.",
               f"- Roll inertia of cradle and pad about the pivot: {ixx:.2e} kg m2 (`[rig] cradle_ixx_kg_m2`, used by the simulator).",
               f"- Body origin (top face of the board) at z = {BODY_Z:.1f} mm; pivot at z = {H:.1f} mm.",
               "", "## Bought parts from the library", "",
               "- Motors, propellers, DevKit, IMU module, battery, its PH 2.0 header, 623ZZ bearings and M3 inserts are "
               "the makerkit's `olivaw_parts` models, placed where the old reference bodies were. The board, its mount "
               "legs, the rubber rings, the capacitors, the MX1.25 motor headers and the female headers are still plain bodies.",
               "- The library's propeller \"a\" is the counter-clockwise blade; this kit letters that blade B. Each "
               "propeller is placed by the way its motor turns, and coloured by the kit's letter (A black, B red). The "
               "kit's real propeller colours are [measure].",
               *[f"- Library model and params.toml differ: {m}. The mount follows params.toml." for m in parts_lib.mismatches()],
               "", "## Print notes", "",
               "- `fit_test` first: it has the 623ZZ seat, an M3 insert hole and the motor clip. If the clip is loose or will "
               "not go on, the can is not 8.5 mm: measure it and correct `[motors] can_diameter_mm`.",
               "- `solder_jig`: print it only after the real board has been measured and `[frame]` corrected. A piece of "
               "cardboard with the outline cut out does the same job in the meantime.",
               f"- `guard` is {GU['ring_width_mm']} mm wide and {GU['ring_height_mm']} mm tall on purpose, under the 2.4 mm rule for "
               "structure: it flies. It is a bumper for blade tips, not a cage for fingers.",
               "- `rig_upright` prints on its outer face, so the bearing seat and the stop peg point up.", ""]
    (HERE / "CAD_REPORT.md").write_text("\n".join(report))
    print("\n".join(report[report.index("## Checks"):]))
    if problems:
        sys.exit("CAD checks failed")


if __name__ == "__main__":
    main()
