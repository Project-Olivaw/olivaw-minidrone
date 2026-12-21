# Olivaw Minidrone: assembly manual

**Juan Manuel Young Hoyos** · [@Youngermaster](https://github.com/Youngermaster) · Project Olivaw

[This robot](https://github.com/Project-Olivaw/olivaw-minidrone) · [Project Olivaw](https://github.com/Project-Olivaw)

PDF version: [olivaw-minidrone-assembly-manual.pdf](olivaw-minidrone-assembly-manual.pdf)

<p align="center"><img src="img/hero.png" width="640"></p>

A solder-it-yourself ESP32 mini drone kit (the circuit board is the frame, four 8520 brushed motors): how to solder its 40 small parts, check the board with a multimeter before any power, and put the drone together. Optional printed parts: a soldering jig, a bumper and a one-axis tether rig. Reverse engineered, designed and simulated. Not built yet: every picture is a drawing, not a photograph.

## Read this first

> **Warning.** **Nothing in this manual was built or photographed.** The kit was reverse engineered from the vendor's schematic, parts list and firmware source; the real parts had not been soldered when this was written. **Every picture is a drawing** made by our CAD and schematic scripts: blocks stand for parts, and **where a part sits on the board in a drawing is a guess**. The white print on your board (the silkscreen) is the authority. Anything not confirmed on the real kit is marked `[measure]` here and in [`hardware/params.toml`](../../hardware/params.toml).

The kit is a small quadcopter whose circuit board is also its frame. It arrives as a bare board and bags of loose surface-mount parts: 40 of them, most 1.6 mm long. This manual takes you from those bags to a drone that passed its electrical checks, in seven builds. Do them in this order.

<p align="center"><img src="img/map.png" width="82%"></p>

|  | Build | What you make |
| --- | --- | --- |
| **A** | Prepare | sort the parts, cut the board panel, set the board in the jig |
| **B** | Solder | lowest parts first: resistors, capacitors, diodes, transistors, regulator, LEDs, connectors, headers last |
| **C** | Check, no power | eyes first, then the multimeter: no short circuit, every pull-down in place |
| **D** | First power | without the DevKit, then with it |
| **E** | Motors | into their mounts, plugged in, each one proven with no propeller |
| **F** | Finish | battery, propellers, the printed bumper |
| **G** | Tether rig | optional, printed: holds the drone so it can only roll, for testing our own firmware |

In the 3D pictures the **coloured** parts are the ones you add in that step, **pale** parts are already there, and a blue arrow shows the way a part goes on.

> **Warning.** **Five rules.** Propellers off for every test on the bench. Never run the motors from USB power: they run from the battery. Check the polarity of every battery before it is plugged in. Safety glasses when soldering, cutting and spinning motors. Never charge or leave a LiPo unattended, and never use one that is swollen or was punctured.

> **Warning.** **Motors can turn before any firmware runs.** Two of the four motor pins of the ESP32 (GPIO 14 and 15, the front motors) pull themselves up after a reset, which puts about 0.6 V on a transistor gate that starts to conduct between 0.4 and 1.1 V. So: flash the DevKit **before** it is ever plugged into the board, never connect the battery while a DevKit with unknown firmware is plugged in, and expect a twitch of the front motors at every power-up and reset. One more reason the propellers stay off.

**Where to look when this manual is not enough.** The kit is a relabelled Cherglow E1 Mini. Its designer publishes a manual and a fault-finding FAQ at [docs.cherglowtech.com](http://docs.cherglowtech.com/) and a 22 minute build video on Bilibili, [BV12vsX6xEDa](https://www.bilibili.com/video/BV12vsX6xEDa/); neither needs an account. They show the designer's own board versions, not `XW_Z1 V2.0`: where they and your board's print disagree, the print wins.

What happens after this manual (stock firmware, our firmware, bench tests, first flight) is in the numbered guide: [`docs/00-overview.md`](../../docs/00-overview.md). Where every fact came from: [`docs/reverse-engineering/`](../../docs/reverse-engineering/README.md) and [`docs/sources.md`](../../docs/sources.md).

## What is in the box

Count your kit against this list before you start, and keep every part in its labelled tape until the moment it is soldered: most of these parts carry no readable marking, and a 47 ohm resistor looks exactly like a 10 k one.

| <img src="img/part-board.png" width="150"> | <img src="img/part-devkit.png" width="150"> | <img src="img/part-imu.png" width="150"> | <img src="img/part-motor.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** drone board | **1 x** ESP32 DevKit | **1 x** MPU-6500 module | **4 x** 8520 motor |

| <img src="img/part-prop.png" width="150"> |
| :---: |
| **4 x** propeller |


| Designator | Part | Size | Qty |
| --- | --- | --- | --- |
| R1, R3, R5, R7 | resistor 47 ohm | 0603 | 4 |
| R2, R4, R6, R8, R11 | resistor 10 k | 0603 | 5 |
| R9, R12, R13, R14, R15 | resistor 1 k | 0603 | 5 |
| R10 | resistor 33 k | 0603 | 1 |
| C1, C2, C3, C4, C6, C8, C9 | capacitor 100 nF | 0603 | 7 |
| C5, C7 | capacitor 22 uF | 0805 | 2 |
| C10, C11 | electrolytic capacitor 470 uF | can, 6.3 mm | 2 |
| D1 .. D4 | Schottky diode 1N5819W | SOD-123 | 4 |
| Q1 .. Q4 | MOSFET AO3416 | SOT-23 | 4 |
| U1 | regulator ME6118A33PG, 3.3 V | SOT-89 | 1 |
| LED1 .. LED5 | LED | 0805 | 5 |
| U2 | battery connector, PH 2.0, 2 pins |  | 1 |
| U3 .. U6 | motor connector, MX 1.25, 2 pins |  | 4 |
| H1, H2 | female header, 15 pins | 2.54 mm | 2 |
| MPU1 | MPU-6500 sensor module | 10 pads | 1 |

Also in the box: four rubber rings (one per motor), motor plugs with leads, a storage box. 0603 means 1.6 x 0.8 mm; 0805 means 2.0 x 1.25 mm. The full list with notes: [`hardware/bom.md`](../../hardware/bom.md).

> **The battery is not in the box, and none of our orders has one yet.** Buy a **1S (3.7 V) LiPo** with a **PH 2.0 plug**, about 500 to 900 mAh (the seller names 900), rated **25C or more**, small enough for the bay under the board (about 40 x 25 x 9 mm `[measure]`), and a 1S charger. One cell is what the regulator and the motors are made for; a toy cell may power the board and still sag when four motors pull about 10 A, and a sagging battery resets the ESP32 in the air. **Never a 2S pack**: the 2S 1200 mAh packs on order are for other robots. A pack with another plug can take one of our PH 2.0 pigtails; check its polarity first.

> If your kit differs from this list (other values, an ESP32-S3 board as the listing says, 716 motors), stop and compare with [`docs/reverse-engineering/04-open-points.md`](../../docs/reverse-engineering/04-open-points.md): the board described here is `XW_Z1 V2.0` with a 30 pin ESP32 DevKit.

## Tools

Most of the bench is already here; the right-hand column says what still has to be bought.

| Tool | Why | Ours |
| --- | --- | --- |
| Soldering iron with temperature control, fine tip (1 to 2 mm) | a big tip covers both pads of a 0603 at once | Fanttik T1 Max |
| Solder wire with flux core | 0.8 mm is thick for 0603: tin one pad, feed very little | lead-free Sn99.3Cu0.7, 0.8 mm |
| Flux pen or paste, no-clean | the one thing that makes small parts easy | **buy** |
| Pointed tweezers | to place and hold every part | **buy** |
| Desoldering braid, about 2 mm | to take solder away: bridges, too much | **buy** |
| Multimeter with beep and diode mode | every check in builds C and D | AstroAI, 2000 counts |
| Loupe, head magnifier or a phone in macro | to look at each joint | phone, or **buy** |
| Small side cutters, a small file | the board panel, the tabs | **buy** |
| Isopropyl alcohol, a brush | to wash the flux off before the checks | **buy** |
| Safety glasses | solder spits, cut tabs fly, motors spin | **buy** |
| Silicone mat, heat-shrink tube | a heat-proof bench; covering new plug joints | have both |
| Wire stripper | battery leads | VCELINK, 14 to 24 AWG |
| Logic analyser (optional) | to see the motor PWM or the sensor's bus | HiLetgo |
| Tape or sticky putty | to hold the board and the headers | **buy** |
| A USB cable that carries data | charge-only cables look the same and do not work | check |

**Our wire is lead-free (Sn99.3Cu0.7).** It melts at **227 degrees C**; the listing's 217 is the figure for other lead-free alloys. Set the iron to **about 350**. Lead-free wets more slowly than leaded solder: put flux on every pair of 0603 pads before the part goes on, because the flux inside the wire burns off before a part this small is done, and give each joint its two or three seconds. A good lead-free joint is a little duller than a leaded one; judge it by its shape. If a joint takes more than three seconds, the tip is dirty or too small: clean it, add flux, do not press harder. Work with fresh air, wash your hands afterwards, keep food away from the bench.

## How to solder parts this small

Practise on the spare resistors first if the seller sent any. Every two-pad part (resistor, capacitor, diode, LED) goes on with the same four moves.

<p align="center"><img src="img/06-two-pad-part.png" width="100%"></p>

A dab of flux on the pads before each part is never wrong. Hold the part down with the tweezers while the first joint cools, or it lifts on one side. Then look at it.

<p align="center"><img src="img/07-joints.png" width="100%"></p>

<p align="center"><img src="img/fig-solder.png" width="72%"></p>

**Fig 1.** The iron touches pad and end cap together; the solder only flows once the joint passes 227 C, and then it climbs the end cap in a concave ramp. Take the wire away first, then the iron, and keep still.

> **To take a part off again:** flux, then heat both ends in turn, quickly, until the part slides; or add solder so one blob covers both ends, and lift the part with the tweezers. Clean the pads with braid before the new part goes on. Pads this small come off the board if you pull on a part that is still soldered.

## A  Prepare

<p align="center"><img src="img/05-board-by-function.png" width="100%"></p>

### A1  Sort the parts and read the board  (no soldering yet)

**You need:** 1 x drone board

<p align="center"><img src="img/t-a1-tapes.png" width="640"></p>

Lay the tapes out in the order of the table in **What is in the box** and write the value on each one. Then read your board: find every designator of this picture in the white print, and note which side each part is on. If a designator of the table is missing on the board, or the board has pads this manual never mentions, stop and write it down: your board is a different revision.

**The panel.** The design this kit descends from ships its board as one panel: the frame, four motor mounts and a battery bracket, joined by small tabs. If yours comes like that, cut the tabs with the side cutters (glasses on: the offcuts fly), file the stubs flat, and keep the small pieces for build E. How the mounts and the bracket attach to the frame was not seen on a real kit `[measure]`: the vendor's photographs are linked from [`docs/sources.md`](../../docs/sources.md), and the designer's build video shows the cut.

### A2  Board into the jig  (`solder_jig`, optional)

**You need:** 1 x soldering jig, 1 x drone board

<p align="center"><img src="img/a2.png" width="640"></p>

The printed jig holds the board flat and still. Without a printer: tape the board to a piece of wood or stick it down with putty at two arms. The board must not move when you push a part with the tweezers.

> If the board has parts on both sides, do the side with more parts first, and do the tall parts (C10, C11, connectors, headers) last whatever side they are on.

## B  Solder

Lowest parts first, so the iron always has room. One value at a time: open one tape, solder all its parts, close it, tick the line. Check each group with the loupe before the next.

Fifteen of the forty parts are resistors, and twelve of them sit in the four motor channels. This is one channel; the table under it names the parts of all four.

<p align="center"><img src="img/02-motor-channel.png" width="86%"></p>

### B1  Resistors  (15 parts, 0603, either way round)

<p align="center"><img src="img/t-b1-resistor.png" width="640"></p>

Resistors have no polarity. **R1, R3, R5, R7** are 47 ohm (gate resistors). **R2, R4, R6, R8** and **R11** are 10 k (the four pull-downs that keep the motors off, and the top of the battery divider). **R9, R12, R13, R14, R15** are 1 k (LED resistors). **R10** is 33 k. A 47 ohm in a 10 k place leaves a motor without its pull-down: this is the group where a mix-up matters, so measure one resistor of each tape with the multimeter before you start. The designer's fault list starts here: a motor that does not turn is usually a dry joint on its 47 ohm resistor, a motor that turns by itself a dry joint on its 10 k.

| Value | Where | Done |
| --- | --- | --- |
| 47 ohm | R1, R3, R5, R7 |  |
| 10 k | R2, R4, R6, R8, R11 |  |
| 1 k | R9, R12, R13, R14, R15 |  |
| 33 k | R10 |  |

<p align="center"><img src="img/01-power.png" width="100%"></p>

<p align="center"><img src="img/fig-power-path.png" width="86%"></p>

**Fig 2.** The same path drawn as parts, one motor channel on the bench: the cell into the battery socket U2, C10 across it, U1 making the 3.3 V the DevKit runs on, and the cell straight to the motor socket, with the MOSFET switching the motor's other lead at the duty the DevKit sets. The positions on this piece of board are a drawing; the silkscreen is the authority.

### B2  Small capacitors  (9 parts, either way round)

<p align="center"><img src="img/t-b2-capacitor.png" width="640"></p>

**C1, C2, C3, C4, C6, C8, C9** are 100 nF (0603). **C5** and **C7** are 22 uF (0805, visibly bigger). Ceramic capacitors have no polarity and no marking at all: never let two tapes be open at once. Do not solder C10 and C11 yet: they are tall.

From here on some parts have a right way round. Soldered backwards, a diode or an electrolytic capacitor can get hot or burst at first power, so each of them gets a check with the multimeter in build C.

<p align="center"><img src="img/08-polarity.png" width="100%"></p>

<p align="center"><img src="img/10-find-the-pads.png" width="80%"></p>

> **The print on the board is the authority, and the board itself can confirm it.** Put the multimeter on continuity (the beep), board not powered. Ground is the pad of the DevKit's GND pin: pin 14 of either header row. Battery plus is the pad of the battery connector U2 that does not beep to ground. If the names printed on your DevKit do not match this picture, trust the names.

### B3  Diodes  (4 parts, SOD-123, POLARITY)

<p align="center"><img src="img/t-b3-diode.png" width="640"></p>

**D1, D2, D3, D4.** The bar on the diode is its cathode. **Put the bar on the part over the bar printed on the board.** The designer warns that the direction of the diodes differs between board versions, so do not copy it from a photograph or a video of another board. Before soldering, confirm it: on the vendor's schematic the cathode is on battery plus, so the pad at the printed bar must beep to battery plus. If it does not, stop and write it down before you solder anything. A diode soldered backwards is a short circuit across the battery the moment its motor switches on, and it burns the transistor.

<p align="center"><img src="img/09-three-leads.png" width="90%"></p>

### B4  Transistors and regulator  (Q1 .. Q4 (SOT-23), U1 (SOT-89))

<p align="center"><img src="img/t-b4-bridge.png" width="640"></p>

The four MOSFETs **Q1 .. Q4** switch the motors; **U1** makes 3.3 V. Each fits its pads only one way. Use little solder on the legs and look for bridges between them. The tab of U1 needs the iron for longer.

### B5  LEDs  (5 parts, 0805, POLARITY)

<p align="center"><img src="img/t-b5-led.png" width="640"></p>

Find the cathode of each LED with the multimeter in diode mode: when the LED glows, the black probe is on its cathode. Many LEDs also carry a mark on the cathode side, but marks differ between makers, so trust the meter. The board print marks the cathode pad; if it is not clear, find it with the beep, as in the table below.

| LED | Its two pads | Which way |
| --- | --- | --- |
| LED1 (power) | one pad beeps to **ground**, or one beeps to **3V3** | cathode on the ground side, anode on the 3V3 side |
| LED2, LED3, LED4, LED5 (one per motor) | one pad beeps to **battery plus**, or one beeps to a pad of that motor's connector | anode on the battery plus side; cathode on the side of the motor connector pad that is NOT battery plus |

> Each LED sits in series with a 1 k resistor, so only one of its two pads beeps to anything. LED2 belongs to motor connector U3, LED3 to U4, LED4 to U5, LED5 to U6. A reversed LED harms nothing: it just stays dark. The design this kit descends from calls the LEDs and the two big capacitors optional; solder them anyway.

### B6  Big capacitors  (C10, C11, POLARITY)

<p align="center"><img src="img/b6.png" width="640"></p>

The two 470 uF cans. The black mark on top is **minus**; the cut corners of the plastic base are on the **plus** side. Minus goes to the pad that beeps to ground. Tin one pad, set the can, then heat the other tab from the side: the pads reach out from under the base. **A reversed electrolytic can burst.** Check twice.

### B7  Connectors  (U2 and U3 .. U6)

<p align="center"><img src="img/b7.png" width="640"></p>

The battery connector **U2** (2 pins, 2.0 mm pitch, the bigger one) and the four motor connectors **U3 .. U6** (2 pins, 1.25 mm pitch). Each has an open side where the plug enters: the outline in the board print shows which way it faces. Solder the mounting tabs as well as the pins: they take the pull when you unplug.

> **Warning.** **The motor connector pins are 1.25 mm apart.** Use very little solder, then check with the beep that the two pins of each connector are NOT joined. A bridge here is a short across the transistor or the battery.

### B8  Sensor module  (MPU1, 10 pads)

**You need:** 1 x MPU-6500 module

<p align="center"><img src="img/b8.png" width="640"></p>

The MPU-6500 module lies flat on the board, its pad names (VCC, GND, SCL, SDA, EDA, ECL, ADO, INT, NCS, FSYNC) over the same names in the board print: VCC is pin 1. If the kit brings a pin strip for it, push the strip through module and board and solder both sides; if not, hold the module flat and fill each hole with solder until it wets the pad below. Six pads carry signals (VCC, GND, SCL, SDA, ADO, NCS); solder all ten, the rest hold it down. It must sit **flat and square**: this is the part that tells the drone which way is up.

### B9  Headers  (H1, H2, last)

**You need:** 1 x ESP32 DevKit

<p align="center"><img src="img/b9.png" width="640"></p>

Plug both 15 pin headers onto the pins of the DevKit first: the DevKit keeps them straight and the right distance apart. Drop the pair into the board, tape it, turn the board over and solder **one** pin of each row. Check that both headers sit flat on the board, reheat and push if not, then solder the other 28 pins. Pull the DevKit off again: the checks of build C are done without it.

> **Soldering done.** Wash the flux off with isopropyl alcohol and a brush, let it dry, and look at every joint with the loupe: shiny, concave, no solder between neighbours, no part standing on one end.

## C  Check, with no power

No battery, no USB, **no DevKit**, no motors. Every line of this table is one measurement with the multimeter. Do not go on to build D until every line is right: each wrong line is a fault that is cheap to find now and expensive to find with a battery.

<p align="center"><img src="img/10-find-the-pads.png" width="86%"></p>

| Check | Meter | Probes | Good | If not |
| --- | --- | --- | --- | --- |
| C1 battery rail | beep | the two pads of U2 | no beep. The ohm reading climbs for a few seconds (C10 charging), then stays far above 1 k | a beep is a short: a reversed diode, a solder bridge on a motor connector or on Q1 .. Q4 |
| C2 3.3 V rail | beep | 3V3 pad and GND pad | no beep, far above 1 k | bridge on U1, on C7, C8, C11 or on the sensor module |
| C3 rails apart | beep | battery plus and 3V3 pad | no beep | bridge between legs of U1 |
| C4 pull-downs | ohms | D15 pad and GND; then D13, D12, D14 | about 10 k each (10 k + 47 ohm) | about 47 ohm or a beep: R2 / R4 / R6 / R8 has the wrong value or is bridged. No reading: a joint is open |
| C5 divider, top | ohms | VP pad and battery plus | about 10 k, or a little less | 33 k: R10 and R11 are swapped |
| C6 divider, bottom | ohms | VP pad and GND | between 20 k and 33 k `[measure]` | 10 k: R10 and R11 are swapped |
| C7 diodes | diode | red on the motor connector pad that is not battery plus, black on battery plus; all four connectors | 0.15 to 0.45 V | no reading: the diode is reversed or open. Do not power the board |
| C8 motor LEDs | diode | the same two pads, probes swapped | no low reading; the LED of that channel may glow faintly | a reading like C7: the diode is reversed |
| C9 connector pins | beep | the two pins of each motor connector | no beep | solder bridge between the pins |
| C10 sensor | beep | VCC pad of the module and 3V3; GND pad of the module and GND | beep, both | the module is turned round or a joint is open |

> The values in C1, C2 and C6 depend on parts we could not measure, so they are given as ranges. What matters there is: no beep, and nothing near zero. Write your readings down and send them: they replace the `[measure]` marks.

## D  First power

### D1  The battery's polarity  (before anything is plugged in)

**You need:** 1 x 1S battery

<p align="center"><img src="img/t-d1-battery.png" width="640"></p>

PH 2.0 battery leads are not standard: two batteries with the same plug can have plus and minus swapped. Set the meter to DC volts, push the probes into the back of the battery plug and find which contact is plus. Then hold the plug next to U2 the way it will go in: plus must meet the pad of U2 that is battery plus. If it does not, do not plug it in: swap the two contacts in the plug housing, or change the battery. Nothing on this board protects it against a reversed battery.

### D2  Power without the DevKit  (battery only)

<p align="center"><img src="img/t-d2-power.png" width="640"></p>

DevKit and motors still off the board. Plug the battery in (a bench supply at 4.0 V limited to 0.3 A is even better). **Good:** the power LED (LED1) lights, the four motor LEDs stay dark, and the meter reads **3.2 to 3.4 V** between the 3V3 pad and GND and the battery's own voltage across U2. Touch U1, the diodes and the two cans after ten seconds: nothing may be warm. Anything else: unplug at once and go back to build C.

> **Warning.** **Flash the DevKit now, alone on its USB cable, before it ever meets the board.** A DevKit with its factory test program, or with nothing on it, leaves the two front motor pins pulled up, and the designer's own FAQ says a board powered like that can spin motors. Back up what the DevKit came with, then write the firmware you will use first: [`docs/05-stock-firmware.md`](../../docs/05-stock-firmware.md) has both steps. Only then go on to D3.

### D3  Plug the DevKit in  (flashed first, battery unplugged)

**You need:** 1 x ESP32 DevKit

<p align="center"><img src="img/d3.png" width="640"></p>

Unplug the battery. Push the flashed DevKit into the headers with its **USB connector on the same side as the battery connector** and the antenna towards the front. All 30 pins must be in, none beside the header, none shifted by one. Then connect USB only: the DevKit's own LED lights, and so does LED1 of the board (the DevKit feeds the 3.3 V rail through its own regulator). The motor LEDs must stay dark.

> **Warning.** **USB alone does not power the motors,** and it is not meant to: the motors hang on the battery rail, which USB does not reach. With USB and battery both connected, two 3.3 V regulators feed the same rail; the vendor does this in normal use, we have not measured it `[measure]`. Plug the battery in only when a test needs it.

## E  Motors

### E1  Motors into their mounts  (4 times, NO propellers)

**You need:** 4 x 8520 motor

<p align="center"><img src="img/e1.png" width="640"></p>

Each motor sits in a rubber ring in its mount. The two motors with **red and blue** wires go **front left and rear right**; the two with **black and white** wires go **front right and rear left**. Push each motor in until all four stand at the same height, lead the wires along the arm to the nearest motor connector and plug them in with **battery and USB disconnected**. If your motors came without plugs, solder the plug leads to the motor wires and cover each joint with heat-shrink tube.

> **Warning.** **From now on a motor can turn whenever the board has power.** Propellers off, wires and fingers clear of the shafts, and expect the two front motors to twitch when the battery goes in or the DevKit resets.

<p align="center"><img src="img/04-motor-layout.png" width="62%"></p>

<p align="center"><img src="img/fig-spin.png" width="62%"></p>

**Fig 3.** Seen from above, front right and rear left turn counter-clockwise and take the B propellers; front left and rear right turn clockwise and take the A propellers. Each pair pushes the body the other way round, so they cancel; to turn the nose left the firmware speeds up the clockwise pair and slows the other. The propeller colours here are a drawing: read the letter moulded on each real propeller.

### E2  Prove each motor  (NO propellers, drone held down)

<p align="center"><img src="img/t-e2-flag.png" width="640"></p>

Stick a small flag of tape on each shaft so you can see it turn, and hold the drone down or tape it to the bench. Run one motor at a time **at low power from our desktop bench app**: it spins nothing until you confirm the propellers are off ([`docs/07-bench-bring-up.md`](../../docs/07-bench-bring-up.md)). For each motor check three things: the **right** motor turns, its LED lights with it, and it turns the way the layout picture says, seen from above. The spin directions and wire colours of the picture come from the vendor's sheet; one independent firmware for this board states the opposite `[measure]`. This test is what decides.

> **Warning.** **The vendor firmware's console also has motor tests (`mfr`, `mfl`, `mrr`, `mrl`), and they are not gentle:** each one runs its motor at **full power for three seconds**, with nothing to stop you if a propeller is on. If you use them: propellers off, drone held down, glasses on, hands away.

| If | Then |
| --- | --- |
| a different motor turns | the DevKit is shifted in its headers, or two motor plugs are swapped |
| a motor turns by itself | a dry joint on its 10 k pull-down, or a burnt transistor: battery out, check C4 for that channel |
| the motor turns the wrong way | first check that the wire colours match the corner; if they do, the two wires are swapped in the plug: lift the tiny latch of each contact, swap them, test again |
| the LED lights but the motor does not turn | the plug is not seated, or the motor is faulty: swap it with its diagonal twin |
| nothing happens on one channel | check C4 again for that channel, then the joints of its transistor |
| the board resets when a motor starts | the battery cannot deliver the current: see troubleshooting in the guide |
| a transistor gets hot | stop. A shorted motor lead, a stalled motor or a reversed diode: check C7 and C9 again |

> Which wire colour is plus is not stated in any source we opened `[measure]`. That is why the test decides, not the colour. Write down what you find for each corner: it settles an open point of [`docs/sources.md`](../../docs/sources.md).

## F  Finish

### F1  Battery  (under the board)

**You need:** 1 x 1S battery

<p align="center"><img src="img/f2.png" width="640"></p>

The battery sits under the centre of the board, in the bracket, its lead towards the tail where the connector is. Fix it so it cannot slide: a rubber band or a strip of hook-and-loop. The drone must balance level when you hold it between two fingers at the middle of the left and right sides.

### F2  Bumper  (`guard`, optional, red PETG)

**You need:** 1 x bumper

<p align="center"><img src="img/f3.png" width="640"></p>

The printed bumper clips onto the four motor cans from above and stops a propeller tip from touching a wall or a finger from the side. It is not a cage: fingers still reach the blades from above and below. Print the fit test first and try its clip on one motor.

### F3  Propellers  (only when the guide says so)

**You need:** 4 x propeller

<p align="center"><img src="img/f1.png" width="640"></p>

Propellers marked **A** go on **front left and rear right**; **B** on **front right and rear left**. Push each one straight onto its shaft. Look from the side: the higher edge of each blade must be the one that leads when the motor turns its way, so that the air goes **down**. Turn every propeller one full turn by hand: it must clear the DevKit, the wires and the bumper. The first time they spin, the drone is held down: all four must blow downwards.

> **Warning.** **The propellers stay off until the guide tells you to put them on.** Every firmware test, every motor test and every calibration is done without them. A 75 mm propeller on an 8520 motor cuts skin and can injure an eye.

## G  The tether rig (optional)

A printed stand that holds the drone by its middle so that it can roll about 35 degrees each way and do nothing else. Our own firmware runs here, with propellers, before it is ever allowed to fly free. Print settings and masses: [`hardware/cad/CAD_REPORT.md`](../../hardware/cad/CAD_REPORT.md).

| <img src="img/part-rig_base.png" width="150"> | <img src="img/part-rig_upright.png" width="150"> | <img src="img/part-rig_cradle.png" width="150"> | <img src="img/part-rig_pad.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** rig base | **2 x** rig upright | **1 x** rig cradle | **1 x** TPU pad |

| <img src="img/part-brg_623.png" width="150"> | <img src="img/part-strap.png" width="150"> |
| :---: | :---: |
| **2 x** 623 bearing | **1 x** strap |


Screws are colour-coded by length in the pictures (real ones are all the same colour):

| Screw | Colour in the pictures |
| --- | --- |
| M3 x 8 | blue |
| M3 x 12 | green |
| M3 x 16 | yellow |

Yellow cylinders are heat-set inserts, light grey discs are washers.

### G1  Uprights  (2 times)

**You need:** 2 x rig upright, 4 x M3 insert, 2 x 623 bearing

<p align="center"><img src="img/g1.png" width="640"></p>

Set two M3 inserts into the foot of each upright from below with the soldering iron (about 230 degrees C for PETG, no force). Push a 623 bearing into the round seat at the top with your thumb: it must stop flush and its inner ring must still turn.

### G2  Cradle

**You need:** 1 x rig cradle, 3 x M3 insert, 1 x TPU pad, 1 x M3 x 16 (yellow)

<p align="center"><img src="img/g2.png" width="640"></p>

One insert into each end of the cradle, one into its underside. Stick the TPU pad on the seat. The M3 x 16 screw in the underside insert is the ballast: screwed in or out, it trims the cradle so the drone hangs level.

### G3  Base, uprights, cradle

**You need:** 1 x rig base, 4 x M3 x 8 (blue), 2 x M3 x 12 (green)

<p align="center"><img src="img/g3.png" width="640"></p>

Screw one upright to the base from below. Hold the cradle between the uprights and pass an M3 x 12 through each bearing into the cradle's end insert, then screw the second upright down. The cradle must swing freely and come to rest level. Clamp the base to the bench.

### G4  Drone on the rig  (propellers still off)

**You need:** 1 x strap

<p align="center"><img src="img/g4.png" width="640"></p>

Seat the drone on the pad, nose along the axle or across it as the bench test asks, and pass the strap over the board and under the cradle. The strap must not press on a part, a wire or the DevKit, and no propeller disc may reach it. Tug the drone: it must not shift.

## What comes next

| Step | Where |
| --- | --- |
| Back up the DevKit, flash and fly the vendor's firmware once | [`docs/05-stock-firmware.md`](../../docs/05-stock-firmware.md) |
| Flash our Rust firmware | [`docs/06-flash-our-firmware.md`](../../docs/06-flash-our-firmware.md) |
| Bench bring-up with the desktop app, propellers off | [`docs/07-bench-bring-up.md`](../../docs/07-bench-bring-up.md) |
| Tethered tests on the rig | [`docs/08-tether-rig.md`](../../docs/08-tether-rig.md) |
| First flight, and what must be true before it | [`docs/09-first-flight.md`](../../docs/09-first-flight.md) |
| When something does not work | [`docs/12-troubleshooting.md`](../../docs/12-troubleshooting.md) |
| Safety, LiPo care | [`docs/13-safety.md`](../../docs/13-safety.md) |

## About this manual

The pictures are drawn from `hardware/cad/olivaw-minidrone-assembly.step` by the scripts in [`tools/`](tools/); the text lives in `tools/content_a.py` and `tools/content_b.py` and `tools/content_c.py`. To rebuild everything after a CAD change, run `./build.sh` in this folder.
