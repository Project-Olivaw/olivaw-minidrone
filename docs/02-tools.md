# 2. Tools

What the build needs, why, and what can be improvised. The buying list is in
[`hardware/bom.md`](../hardware/bom.md), sections 2 and 3.

## For the soldering

| Tool | Why | Without it |
| --- | --- | --- |
| Iron with temperature control, fine tip (1 to 2 mm chisel or cone) | 0603 parts sit on pads under a millimetre wide; an unregulated iron overheats and lifts them | not really possible |
| Solder wire 0.5 mm or thinner, flux core | thicker wire feeds too much at once and bridges | 0.8 mm works for the headers only |
| **Flux** (pen or paste, no-clean) | makes solder flow onto the pad instead of balling on the tip. The single biggest difference for a first-timer | joints that look dull and do not hold |
| Fine pointed tweezers | to hold a part 1.6 mm long | not possible |
| Desoldering braid | removes a bridge or too much solder in two seconds | a bridge stays a bridge |
| Magnifier: loupe, head magnifier, or the phone's macro camera | a joint cannot be judged by eye at this size | photograph and zoom |
| Tape (Kapton or masking), sticky putty | holds the board, the module and the headers square | a second pair of hands |
| Isopropyl alcohol, a brush | flux residue hides bad joints and is sticky | leave no-clean flux; it is ugly, not harmful |
| Brass wool or damp sponge | a clean tip transfers heat | |
| Small side cutters, a file | to free parts from the panel and trim pins | |
| Safety glasses | solder spits; cut pins fly | not optional |

Optional and useful: the printed soldering jig (`hardware/cad/`, print it only after measuring
the real board; a piece of cardboard with the outline cut out does the same), a silicone mat,
a fan pulling fumes away from your face.

Lead-free solder needs about 350 degrees C at the tip, leaded about 320. Stay as low as gives a
joint in two to three seconds.

## For the checks

| Tool | Why |
| --- | --- |
| **Multimeter** with continuity beep, resistance, diode test and DC volts | every check before power, the battery's polarity, the 3.3 V rail, the ADC calibration. The build is not safe without one |
| Fine probe tips or two sewing needles taped to the probes | the pads are small |
| Bench supply with a current limit | optional: first power at 4.0 V limited to 0.3 A means a short makes a number on a display and not smoke. A battery works; the checks before it matter more |

## For the firmware

A Mac, Linux or Windows computer. This guide is written and tested on macOS; the scripts are
shell scripts.

| Tool | For | Install |
| --- | --- | --- |
| `espflash` | back up, restore, flash, serial monitor | `cargo install espflash` |
| Rust with the Espressif toolchain | building our firmware | `cargo install espup && espup install`, which writes `~/export-esp.sh` |
| `uv` | the simulator and the code generator (Python) | see the uv project's install page |
| Docker | only to rebuild the manual's PDF | |
| Node and pnpm | only for the phone app and the video | |

No USB driver is needed on current macOS for the CH340: plug the DevKit in and look for a new
`/dev/cu.usbserial-...` or `/dev/cu.wchusbserial...`. Installing the chip maker's driver on top
of Apple's creates a second, broken port ([sources.md](sources.md), T7). The vendor's own
instructions are for Windows (a driver installer and Espressif's Flash Download Tool); we do
not use them.

## For the motors and the flight

| Tool | Why |
| --- | --- |
| Tape, to make a small flag on each motor shaft | to see which way a motor turns without a propeller |
| A way to hold the drone down: a strap, a weight on the battery bracket, a hand that is not near the motors | every test with propellers on before the first flight |
| Calipers | the `[measure]` list |
| Kitchen or pocket scale, 0.1 g or better | masses; with a motor taped to it upside down it is a thrust stand ([11-tuning.md](11-tuning.md)) |
| The printed tether rig, two 623 bearings, M3 screws and inserts | proves our firmware on one axis before free flight ([08-tether-rig.md](08-tether-rig.md)) |
| LiPo bag or a metal box | charging and storage |

## What you can skip

A hot-air station, solder paste and a microscope are how such boards are often built.
None is needed: every part on this board can be soldered with an iron, one pad tinned first
(the manual shows the method). An oscilloscope would answer three of the open points directly
and is not required for a flying drone.
