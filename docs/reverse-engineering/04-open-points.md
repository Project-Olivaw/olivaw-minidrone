# Open points: every `[measure]`

Nothing in this repository was measured on the real kit. This page is the list of what the
bench has to decide, what we assume until then, how to settle each point with the tools in
[../02-tools.md](../02-tools.md), and where the answer goes. When a point is settled: change
the value in `hardware/params.toml`, replace its `[measure]` tag by `[measured YYYY-MM-DD]`,
run `cd sim && uv run mini codegen && uv run mini fixtures`, then `scripts/verify.sh`, and
tick the row here.

Where sources contradict each other, the full statement of who says what is in
[../sources.md](../sources.md), "Disagreements between sources". The row numbers below refer
to that table.

## First: before the soldering iron is hot

| # | Question | Working assumption | How to settle | Row |
| --- | --- | --- | --- | --- |
| 1 | Classic ESP32 or ESP32-S3? | classic, 30 pins | read the metal shield (ESP-WROOM-32); count 2 x 15 pins; `espflash board-info` | 1 |
| 2 | 8520 or 716 motors? | 8520 | calipers on the can: 8.5 x 20 mm or 7 x 16 mm | 2 |
| 3 | Motor shaft 1.0 or 1.2 mm? | 1.0 | calipers; it decides which propellers fit | 2 |
| 4 | Is the board printed "XW_Z1 V2.0"? | yes | read the silkscreen | |
| 5 | USB chip on the DevKit | CH340 | read the chip beside the USB connector; `--list-ports` in the bench app shows vendor 1a86 | |
| 6 | Diode orientation on this board revision | bar on the part over the bar printed on the board | bare board: continuity from the bar-side pad of D1..D4 to battery plus must beep | 8 |
| 7 | Where each part goes, and which way round | the designators in the manual's tables; **placement in our drawings is a guess** | the silkscreen. The designer's interactive map (K12) is for another revision | |
| 8 | Polarity of your battery's plug | unknown: PH 2.0 leads are not standard | manual step D1: meter on the plug before it goes in | |
| 9 | Which motor wire colour is plus | not stated anywhere | bench test E2: if a motor turns the wrong way, its two contacts are swapped | 7 |

## Electrical, at first power

| # | Question | Working assumption | How to settle |
| --- | --- | --- | --- |
| 10 | Resistance across the battery pads, unpowered (check C1) | climbs, ends far above 1 k | multimeter; write the reading down |
| 11 | Resistance 3V3 to ground (check C2) | above 1 k | multimeter |
| 12 | Divider bottom reading (check C6) | 20 k to 33 k in circuit | multimeter |
| 13 | 3.3 V rail with battery only | 3.2 to 3.4 V | manual step D2 |
| 14 | USB and battery together: two regulators on one rail | harmless (the vendor does it) | measure 3V3 with USB only, battery only, both; feel U1 and the DevKit regulator |
| 15 | Does the ROM print its boot log (GPIO15 partly pulled down)? | either | `scripts/monitor.sh`, press EN |
| 16 | Gate voltage of Q1 and Q4 while the DevKit is held in reset | about 0.6 V | multimeter on the gate, EN held; propellers off |
| 17 | Do the front motors move at reset or while flashing? | they may | watch them; this is why the DevKit is flashed off the board |
| 18 | How long the gates float at boot | a few hundred milliseconds | oscilloscope, or the motor LEDs |
| 19 | Does the board reset when motors start (brown-out)? | not with a 25C cell | step each motor in the bench app, watch for a reconnect; row 10 of `sources.md` |
| 20 | Receiver pin: GPIO4 or GPIO16? | 4 | continuity from H3 signal pad to D4 and RX2; only if a receiver is ever fitted (row 4) |

## Motors and propellers

| # | Question | Working assumption | How to settle | Row |
| --- | --- | --- | --- | --- |
| 21 | Spin directions | front left and rear right clockwise (red and blue wires, propeller A); front right and rear left counter-clockwise (black and white, B). **One independent firmware states the opposite** | tape flag on each shaft, one motor at a time from the bench app, look from above. Then, propellers on and drone held down: all four blow downwards | 7 |
| 22 | Corner of each channel | M1 front right, M2 rear right, M3 rear left, M4 front left | the bench app's pin check | 3 |
| 23 | Propeller diameter, marks and colours | 75 mm, A and B moulded near the hub. The drawings colour A black and B red; the real colours are unknown | ruler; look at the hub | 12 |
| 24 | Maximum thrust of one motor | 0.35 N | thrust stand: motor on a kitchen scale, [../11-tuning.md](../11-tuning.md) | |
| 25 | Thrust curve shape | 30 percent linear, 70 percent quadratic | the same stand, five duties | |
| 26 | Thrust time constant | 50 ms | step response on the rig | |
| 27 | Yaw torque per newton | 8 mm | yaw response once hovering; affects yaw gain only | |
| 28 | Stall and hover current | 2.5 A and 1.0 A per motor | bench supply with a current display, or a meter in series; brief | |
| 29 | Motor, mount and propeller masses | 5.0, 1.5, 0.8 g | 0.01 g scale | |
| 30 | PWM frequency: is 20 kHz right for this MOSFET and motor? | yes | oscilloscope on gate and drain at 20, 25, 78 kHz; without one, a finger on each MOSFET after 60 s at hover duty, propellers off | 6 |

## Airframe and masses

| # | Question | Working assumption | How to settle |
| --- | --- | --- | --- |
| 31 | Motor square | 84.4 mm (from the vendor's cover file) | calipers, shaft centre to shaft centre |
| 32 | Core size, arm width, board thickness | 46, 8, 1.6 mm (from a photograph) | calipers. The jig's pocket depends on the outline: measure the board before printing the jig |
| 33 | Height of the motor cans, feet, battery bay | 19, 20, 12 mm | calipers; the bumper's clip height depends on the first |
| 34 | Soldered board mass | 16 g | scale |
| 35 | DevKit mass and size, row spacing, header height | 9.6 g; 51.5 x 28 mm; 25.4 mm; 8.5 mm. The CAD parts library draws the DevKit 52.4 mm long, the figures with rows 22.86 mm apart | scale and calipers. Some 30-pin boards have another row spacing: check it fits H1 and H2 before soldering them |
| 36 | Battery size and mass | 40 x 25 x 9 mm, 20 g | scale and calipers |
| 37 | Centre of gravity | at the board centre | balance on a ruler edge, both ways |
| 38 | Drag coefficients | guesses | not needed before free flight |
| 39 | Does the panel have break-off tabs, and how do the motor mounts attach? | unseen | look; the designer's video (V1) shows it |

## Sensor and software

| # | Question | Working assumption | How to settle |
| --- | --- | --- | --- |
| 40 | IMU orientation on the board | chip X to the right, chip Y to the front | bench app tilt check: level reads +1 g on z; nose down and left side up have the signs listed in `params.toml`. If not, change `mount_rotation` |
| 41 | SPI mode | 3 | if WHO_AM_I reads 0x00 or 0xFF with good joints, try 0 |
| 42 | WHO_AM_I value | 0x70 (0x71, 0x73 accepted) | printed at boot. Another value: the module carries another chip |
| 43 | Gyro and accelerometer noise and bias | 0.1 deg/s, 0.01 g, 2 deg/s | 10 s of telemetry at rest, logged by the bench app |
| 44 | ADC calibration | nominal line, gain 1.000, offset 0 | two points against a multimeter, [../derivations/06-battery-adc.md](../derivations/06-battery-adc.md) |
| 45 | Does our firmware boot, hold 500 Hz, and keep the radio up? | builds; never run | boot log; the bench app shows the measured loop rate |
| 46 | Do the designed gains fly? | stable in simulation with margins | the tether rig first: [../08-tether-rig.md](../08-tether-rig.md), then [../11-tuning.md](../11-tuning.md) |
| 47 | Rig friction and pendulum stiffness | guesses | release from 20 degrees with motors off, count the swings |
| 48 | Which stock image the DevKit ships with, if any | unknown | scan for networks before flashing anything and write down the name (row 5) |

## Could not be opened, so not verified

- The current MPU-6500 product specification and register map on the maker's site (HTTP 503);
  revision 1.0 was read from a mirror. Check the register constants in
  `firmware/mini-imu/src/regs.rs` against the current document before trusting an odd reading.
- The vendor's 685 MB tutorial video and the rest of the Baidu pack beyond what a buyer
  republished.
- The designer's current firmware image (K13): its address answered, the file was not
  downloaded or read.
- Colombia's rules for small unmanned aircraft: no official page was opened, so this
  repository quotes no weight or distance limit. Check with Aerocivil before flying outdoors
  ([../13-safety.md](../13-safety.md)).

The complete list of what was unreachable and what was tried is in
[../sources.md](../sources.md), "Not reachable".
