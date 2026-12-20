# 3. Soldering

The soldering has its own document, with a picture for every step:

- **[The manual as a web page](manual/README.md)**
- **[The manual as a PDF](manual/olivaw-minidrone-assembly-manual.pdf)** (print it; it is made
  to lie next to the board)

This page is the short version and the reasons.

**Every picture in the manual is a drawing made from our model of the board, not a photograph
of it.** Where a part sits in a drawing is a guess. Which designator a part belongs to comes
from the schematic and is reliable. On the real board, find the designator printed on the
silkscreen and solder there: **the silkscreen is the authority**.

Two outside references show the real thing, neither needing an account
([sources.md](sources.md), V1 and K12):

- the designer's build video, <https://www.bilibili.com/video/BV12vsX6xEDa/>;
- the designer's click-on-the-board parts map, <https://pcbbom.cherglowtech.com/pcb/E1MiniV1.3Y>.
  It is for their V1.3Y board, not for XW_Z1 V2.0: use it to see what a part looks like in
  place, not to decide orientation.

## The order, and why

Lowest parts first, so the board always lies flat and the iron always reaches.

| Step | Parts | Watch for |
| --- | --- | --- |
| A | sort the tapes, tape the board down | one value on the table at a time |
| B1 | 15 resistors | four values: 47 ohm (gates), 10 k (pull-downs and divider top), 1 k (LEDs), 33 k (divider bottom, only one). No direction |
| B2 | 7 small capacitors, 2 medium | no markings at all: straight from the tape to the pad |
| B3 | **4 diodes** | **direction.** Bar on the part over the bar printed on the board |
| B4 | 4 transistors, 1 regulator | they only fit one way; bridges between legs |
| B5 | 5 LEDs | direction; optional parts, useful indicators |
| B6 | 2 large capacitors | direction; the tallest surface-mount parts |
| B7 | battery socket, 4 motor sockets | direction of the housing; the motor sockets' pins are 1.25 mm apart |
| B8 | sensor module | flat, square, the right way round |
| B9 | 2 header strips | perfectly upright: tack one pin, check with the DevKit, then the rest |

## The technique in four lines

1. Put a little solder on **one** pad of the footprint.
2. Hold the part with tweezers, melt that solder, slide the part in, take the iron away, then
   let go.
3. Flux, then solder the other end. Two to three seconds.
4. Go back to the first end with a touch of fresh solder.

Practise on a spare resistor first if the kit has spares. A good joint is a small shiny ramp
from the pad up the end of the part. A ball sitting on the end is not attached to the pad.

## The mistakes that cost a transistor

The designer's fault list ([sources.md](sources.md), K10) names the same few causes again and
again. Each has a check in the next page.

| Mistake | What it does | Caught by |
| --- | --- | --- |
| A diode the wrong way round | shorts the battery through the transistor the first time it switches: the transistor burns | checks C7 and C8 |
| A dry joint on a 10 k pull-down | that motor runs by itself as soon as the battery is in | check C4 |
| A dry joint on a 47 ohm gate resistor | that motor never turns | check C4 |
| A bridge on the regulator or a transistor | short across the battery or the 3.3 V rail | checks C1, C2, C3 |
| A bridge between the two pins of a motor socket | that channel is a short across the battery when it switches on | check C9 |
| The sensor module turned round | 3.3 V on the wrong pins: the module may not survive | check C10, before power |

## About the diodes

On this board the schematic puts each diode's cathode (the end with the bar) on the battery's
plus. The designer warns that the orientation of the footprint differs between board versions
and that the printed bar is the reference; our board is a revision nobody has documented. So
before soldering D1 to D4, on the bare board: multimeter on continuity, one probe on the plus
pad of the battery socket, the other on the diode pad at the printed bar. **It must beep.** If
it beeps on the other pad instead, the silkscreen and the circuit disagree: stop, photograph,
and follow the circuit (cathode to battery plus). Note it in
[reverse-engineering/04-open-points.md](reverse-engineering/04-open-points.md).

## When a part has to come off

Flux, heat one end, then the other, alternating quickly until the part slides; or put a blob
of solder across both ends so that they melt together, and wipe the part off. Clean the pads
with braid. Do not pull: the pad comes with it.

## Afterwards

Clean the flux, look at every joint under magnification, and go to
[04-electrical-checks.md](04-electrical-checks.md). Do not plug anything in yet.
