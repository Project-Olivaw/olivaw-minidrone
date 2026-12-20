# Reverse-engineering record

**Status: reverse engineered, designed and simulated. Not built yet.** Everything here was read
off documents and source code. Nothing was measured on the real kit, which is still loose parts.
Whatever only the bench can decide is tagged `[measure]` and collected in
[04-open-points.md](04-open-points.md).

## What the kit is

The AliExpress listing (item 1005013106847900, brand Zave) sells a board printed "XW_Z1 V2.0" with
firmware called "XW-Drone". It is a relabelled **Cherglow E1 Mini**, an open hardware design
published by its designer on OSHWHub, running a fork of the **Flix** flight controller. That one
finding opened everything the Baidu download was hiding: the designer keeps public documentation
at <http://docs.cherglowtech.com/> and a full soldering video on Bilibili (BV12vsX6xEDa, 22
minutes), neither of which needs an account. The trail, with every link, is in
[../sources.md](../sources.md).

The listing text is wrong in two places, and the schematic, the parts list and the designer all
agree against it: the board takes a **classic ESP32 DevKit V1 (30 pins)**, not an ESP32-S3, and
the motors are **8520**, not 716. Both stay `[measure]` until the parts on the table are read.

## The pages

| Page | What it holds |
| --- | --- |
| [01-circuit.md](01-circuit.md) | The schematic, net by net, redrawn in our words, with what each part is for |
| [02-pin-map.md](02-pin-map.md) | Every DevKit pin: what the board connects it to, and what its reset state means |
| [03-stock-firmware.md](03-stock-firmware.md) | What the vendor firmware does, as behaviour: networks, console, calibration, failsafes, and the two different stock images |
| [04-open-points.md](04-open-points.md) | Every `[measure]`: what we assume, how to settle it, where the answer goes |
| [05-licence.md](05-licence.md) | What we were allowed to read, what we did not copy, and why |

## How it was done

1. **The schematic.** The vendor's `SCH_XW_Z1_V2.0.pdf` (source K2) was read part by part and
   redrawn by script in `hardware/schematics/`. Our drawings are new: no vendor artwork is in
   this repository.
2. **The vendor's source code.** Read for hardware facts (which pin, which frequency, which
   divider ratio) and for behaviour (what the console commands do, when it disarms). No line of
   it was copied or translated. Our firmware is written from our own derivations
   (`docs/derivations/`).
3. **The vendor's protective cover**, an STL file, was measured with a script: its four hub
   holes give the motor square, 84.4 mm, the only dimension of the airframe that comes from a
   file and not from a photograph.
4. **Datasheets** for the regulator, the MOSFET, the ESP32 and the IMU were opened and the
   numbers that matter were checked against the circuit (the gate voltage at reset, the dropout
   of the regulator, the ADC range).
5. **A second, independent search** (the research record in `docs/sources.md`) went looking for
   people who built this kit. It found the designer, nine other builds and forks of this kit,
   and thirteen places where sources disagree. Those are listed there with the bench check that
   settles each one.

## What is confirmed, and by what

"Confirmed" here means: two or more independent sources agree. It never means measured.

| Fact | Sources that agree |
| --- | --- |
| Motor pins 15, 13, 12, 14 (front right, rear right, rear left, front left) | schematic, pack firmware, current upstream firmware, two independent firmwares |
| IMU on SPI: SCK 18, MISO 19, MOSI 23, CS 5 | schematic, pack firmware, upstream, an independent firmware, Flix |
| Battery divider 10 k over 33 k into GPIO36 | schematic, pack firmware, an independent firmware |
| Low-side AO3416 with 47 ohm gate resistor and 10 k pull-down | schematic, parts list |
| Motor square about 84 mm | cover STL (84.4 mm); the designer's 118 mm wheelbase is its diagonal within 1.5 mm |
| All-up mass about 80 g | the designer's figure; our estimates add up to 83 g with the bumper |

Not confirmed by anybody but one document: the wire colours and spin directions (the vendor
sheet, and one independent firmware states the opposite), the diode orientation of this board
revision, and the receiver pin. See [04-open-points.md](04-open-points.md).
