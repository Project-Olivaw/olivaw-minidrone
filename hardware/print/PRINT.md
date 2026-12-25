# Print it

**Sliced, not printed yet.** The drone's sizes are still estimates: do the fit test, and measure before the jig and the bumper.

Open a file in [OrcaSlicer](https://github.com/SoftFever/OrcaSlicer), slice, upload, print. The settings are inside, for a Creality Ender-3 V3 KE with a 0.4 mm nozzle; with another printer, pick yours after opening. Print in the order of the numbers, and never scale a part. Grams and times are the slicer's, supports included.

| Spool | Grams | Beds |
| --- | --- | --- |
| black TPU 95A | 2 | 1 |
| red PETG | 12 | 2 |
| white Rapid PETG | 171 | 3 |
| **All** | **186** | **6, 8h 11m** |

## 1 fit test

Try the clip on a real motor and a 623 bearing in the seat before printing anything else.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [red-petg/01-fit-test.3mf](red-petg/01-fit-test.3mf) | fit_test | Olivaw Fit 0.20mm | red PETG, 4 g | 0h 15m |

## 2 solder jig

Optional. Wait until the real board is measured and `[frame]` in `hardware/params.toml` is right; cardboard with the outline cut out does the same job until then.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [white-rapid-petg/02-solder-jig.3mf](white-rapid-petg/02-solder-jig.3mf) | solder_jig (optional) | Olivaw Strong 0.20mm | white Rapid PETG, 36 g | 1h 14m |

## 3 bumper

Optional. Only when the clip of the fit test holds a motor and the propeller is measured. It keeps blade tips off a wall; it does not protect fingers.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [red-petg/03-bumper.3mf](red-petg/03-bumper.3mf) | guard (optional) | Olivaw Fit 0.20mm | red PETG, 8 g | 0h 35m |

## 4 tether rig

The rig holds the drone for its first tests: it can only roll.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [black-tpu-95a/04-tether-rig.3mf](black-tpu-95a/04-tether-rig.3mf) | rig_pad | Olivaw Flex 0.20mm TPU | black TPU 95A, 2 g | 0h 13m |
| [white-rapid-petg/05-tether-rig.3mf](white-rapid-petg/05-tether-rig.3mf) | 2 x rig_upright | Olivaw Fit 0.20mm | white Rapid PETG, 42 g | 2h 05m |
| [white-rapid-petg/06-tether-rig.3mf](white-rapid-petg/06-tether-rig.3mf) | rig_base, rig_cradle | Olivaw Strong 0.20mm | white Rapid PETG, 94 g | 3h 49m |

## Notes

- `fit_test`: Same spool and preset as the bumper. If the clip is loose or will not go on, measure the motor and correct `[motors] can_diameter_mm`. The 623ZZ seat is 10.30 mm in the model, measured in orange PLA+ on another robot and not tried in PETG: too tight or loose, change `[bearing] seat_mm` in `hardware/params.toml`, run `hardware/cad/cad.sh` and `./print.sh` before you print the uprights.
- `guard`: It flies: the simulator assumes 8.0 g and the slicer gives 7.3 g for the part alone; the other 1.0 g of the file are brim. Cut the brim off, then weigh it.
- `rig_base`: Flat, screw head recesses down.
- `rig_upright`: Lies on its outer face: the bearing seat and the stop peg point up.
- `rig_cradle`: Printed solid on purpose: the simulator's roll inertia of the rig ([rig] cradle_ixx_kg_m2) is worked out for a solid cradle.

Made by `olivaw_print/make.py` from [print.toml](print.toml): edit that, then run `./print.sh`. To have the presets in your own OrcaSlicer: close it, then `python3 olivaw_print/orca.py install` (Python 3.11 or newer).
