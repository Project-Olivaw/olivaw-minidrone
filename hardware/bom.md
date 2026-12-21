# Bill of materials

Status: **reverse engineered, designed and simulated. Not built yet.** The kit list below was read
from the seller's parts list and the vendor's schematic, not counted on a real kit: count yours
against it before soldering, and write down any difference
([the open points and how to settle each](../docs/reverse-engineering/04-open-points.md)).

Markings printed on the parts are deliberately not listed: none was read off a real part. Keep
every part in its labelled tape until the moment it is soldered, and measure resistors with the
multimeter if a label is lost.

## 1. In the kit

### Soldered on the board

| Designator | Part | Package | Qty | Has a right way round |
|---|---|---|---|---|
| R1, R3, R5, R7 | resistor 47 ohm | 0603 | 4 | no |
| R2, R4, R6, R8, R11 | resistor 10 k | 0603 | 5 | no |
| R9, R12, R13, R14, R15 | resistor 1 k | 0603 | 5 | no |
| R10 | resistor 33 k | 0603 | 1 | no |
| C1, C2, C3, C4, C6, C8, C9 | capacitor 100 nF, 25 V | 0603 | 7 | no |
| C5, C7 | capacitor 22 uF | 0805 | 2 | no |
| C10, C11 | electrolytic capacitor 470 uF | SMD can, 6.3 mm | 2 | **yes** |
| D1, D2, D3, D4 | Schottky diode 1N5819W (the schematic prints B5819W) | SOD-123 | 4 | **yes** |
| Q1, Q2, Q3, Q4 | N-channel MOSFET AO3416 | SOT-23 | 4 | fits one way |
| U1 | 3.3 V regulator ME6118A33PG | SOT-89-3 | 1 | fits one way |
| LED1 .. LED5 | LED | 0805 | 5 | **yes** |
| U2 | battery connector PH 2.0, 2 pins | through the board or SMD `[measure]` | 1 | **yes** |
| U3, U4, U5, U6 | motor connector MX 1.25, 2 pins | SMD | 4 | **yes** |
| H1, H2 | female header 1 x 15, 2.54 mm | through hole | 2 | no |
| MPU1 | MPU-6500 module, 10 pads | module | 1 | **yes** |

That is 40 small parts, 5 connectors, 2 headers and 1 module. Sellers usually add a few spare
resistors and capacitors; do not expect spares of the rest.

The schematic also draws a 3 pin receiver header H3 and four 3 pin connectors U7 .. U10 for
brushless speed controllers. They are not in the seller's parts list and the drone does not need
them: leave those pads empty.

### Not soldered

| Part | Qty | Notes |
|---|---|---|
| Drone board `XW_Z1 V2.0` | 1 | the frame: the arms, motor mounts and battery bracket are part of the panel |
| ESP32 DevKit, 30 pins | 1 | classic ESP32 (not the S3 the listing names), CH340 USB serial |
| Coreless motor 8520 | 4 | two with red and blue wires, two with black and white |
| Motor plug with leads, 1.25 mm | 4 | only if the motors come without plugs |
| Propeller | 4 | two marked A, two marked B; diameter `[measure]` |
| Rubber ring | 4 | holds each motor in its mount |
| Storage box | 1 | |

The battery is not shipped.

## 2. To buy: battery

**No 1S pack is in any of our orders yet.** The packs on the bench or on their way are 2S 7.4 V
(1200 mAh, SM3P plug) and 3S 11.1 V: both are for other robots, and either one destroys this board.

| Item | Qty | Notes |
|---|---|---|
| LiPo 1S 3.7 V, PH 2.0 plug | 2 or more | the seller names 900 mAh; anything from about 500 to 900 mAh flies. **25C or more** (what the designer and Flix both ask for): four 8520 motors can ask for about 10 A. It has to fit the bay under the board: about 40 x 25 x 9 mm `[measure]` |
| 1S LiPo charger with a PH 2.0 lead | 1 | charge at 1C or less, never unattended |
| LiPo bag or a metal box | 1 | for charging and storage |

Why these numbers: one cell is what the regulator and the motors are made for (4.2 V full, 3.5 V
the firmware's floor); the C rating times the capacity is the current the pack can give without
sagging, and a sag under 3.3 V resets the ESP32 in the air; the bay and the 20 g budget in
`hardware/params.toml` set the size.

**Check the polarity of every battery before plugging it in.** PH 2.0 leads are not standard: two
batteries with the same plug can have red and black swapped. On this board pin 1 of U2 is plus.
The manual shows how to check with a multimeter. A pack with another plug can take one of our
PH 2.0 pigtails (we have 20): change one wire at a time, heat-shrink each joint, and check the
polarity before it meets the board. Cells sold for toys may power the board but sag under four
motors. The PH 2.0 plug itself is rated 2 A and runs above that here, as on most toy drones, so
some sag is normal: see [troubleshooting](../docs/12-troubleshooting.md).

## 3. Tools for the soldering: what we have, what to buy

Ours are on the bench (`roadmap/hardware-pool.md` in the Project Olivaw roadmap).

| Tool | Status | Notes |
|---|---|---|
| Soldering iron with temperature control | **have**: Fanttik T1 Max, cordless | set about 350 C for our lead-free wire. A fine conical or small chisel tip, 1 to 2 mm: check which tips came with it |
| Solder wire with flux core | **have**: lead-free Sn99.3Cu0.7, 0.8 mm, 2 x 50 g | it melts at 227 C (the listing's 217 C is the figure for other lead-free alloys such as SAC305). 0.8 mm is thick for 0603: tin one pad, then feed very little. A 0.5 mm reel is easier, optional |
| Silicone work mat | **have** | heat-proof; small parts show up on it |
| Heat-shrink tube, 5:1 | **have** | over each joint if the motors or the battery need new plugs |
| Multimeter with continuity beep and diode mode | **have**: AstroAI, 2000 counts | every check in the manual uses it; check it has the diode mode |
| Wire stripper | **have**: VCELINK, 14 to 24 AWG | for battery leads; the motor leads may be thinner than 24 AWG `[measure]` |
| Logic analyser | **have**: HiLetgo, USB | optional: shows the motor PWM and the sensor's SPI if something does not answer |
| JST PH 2.0 2-pin pigtails, 100 mm | **have**: 20 | to give a battery the right plug |
| Flux pen or flux paste (no-clean) | to buy | the single thing that makes SMD soldering easy, and lead-free needs more of it: the wire's core flux burns off before an 0603 is done |
| Fine tweezers, pointed (ESD if possible) | to buy | one straight, one angled if you can |
| Desoldering braid, 1.5 to 2 mm | to buy | to remove bridges and excess |
| Magnifier: loupe 10x, head magnifier or phone macro | to buy, or use the phone | to inspect joints |
| Side cutters, small | to buy | to cut the board panel and header pins |
| Small file or sanding stick | to buy | to smooth the panel tabs |
| Isopropyl alcohol and a brush or cotton swabs | to buy | to clean the flux |
| Brass wool or a damp sponge | to buy | to keep the tip clean; lead-free wears tips faster |
| Safety glasses | to buy | for soldering, cutting, and every test with motors |
| Kapton or masking tape, a sticky putty | to buy | to hold the board and the headers |
| USB cable that carries data | check | one that fits the DevKit's connector; many charge-only cables look the same |

Good to have: a fume extractor or an open window and a fan, a helping hand, a solder sucker, a
bench supply with a current limit (set 4.0 V, 0.3 A for the first power-up).

## 4. Printed parts (ours, optional)

Generated by `hardware/cad/cad.sh`; masses and sizes in
[the CAD report](cad/CAD_REPORT.md). Colours follow the Olivaw brand: white body, red accent,
black TPU.

| Part | Spool | Purpose |
|---|---|---|
| `solder_jig` | white ELEGOO Rapid PETG | holds the board flat while soldering |
| `fit_test` | red ELEGOO PETG, the bumper's filament | one clip and one ring to test the fit on a motor before printing the bumper |
| `guard` | red ELEGOO PETG | bumper ring around the four propellers |
| `rig_base`, `rig_upright` x2, `rig_cradle` | white ELEGOO Rapid PETG | the tether rig: the drone can only roll |
| `rig_pad` | black TPU 95A | soft seat between the cradle and the board |

## 5. Hardware for the tether rig

| Item | Qty |
|---|---|
| Bearing 623 (3 x 10 x 4 mm) | 2 |
| Screw M3 x 12 | 2 |
| Screw M3 x 8 | 4 |
| Screw M3 x 16 | 1 |
| Heat-set insert M3 | 7 |
| Hook-and-loop strap, 10 to 12 mm wide | 1 |
| Clamp or weights to hold the base to the bench | 1 |
