# 1. What is in the box

The complete list with designators is [`hardware/bom.md`](../hardware/bom.md); the manual's
first chapter shows the same with pictures. This page is what to do with the box before any
heat: count, read, measure. Ten minutes here settle the two places where the listing is wrong
and several `[measure]` points.

**Leave every part in its labelled tape or bag until the moment it is soldered.** A 0603
resistor out of its tape is a grain with no name. Capacitors carry no marking at all.

## Count

| Bag | Expect |
| --- | --- |
| Resistors | 47 ohm x 4, 10 k x 5, 1 k x 5, 33 k x 1 (often a few spares) |
| Capacitors | 100 nF x 7, 22 uF x 2, and two 470 uF cans |
| Diodes | 4, with a line at one end |
| Transistors (3 legs, tiny) | 4 |
| Regulator (3 legs and a tab) | 1 |
| LEDs | 5 |
| Connectors | 1 battery socket (2.0 mm pitch), 4 motor sockets (1.25 mm pitch, much smaller) |
| Headers | 2 strips of 15 sockets |
| Sensor module | 1 small board with a 10-pin strip |
| Board | 1, with arms; motor mounts and battery bracket may be part of the same panel `[measure]` |
| DevKit | 1 |
| Motors | 4: two with red and blue wires, two with black and white |
| Propellers | 4: two marked A, two marked B |
| Rubber rings | 4 |

Missing or different: note it, photograph it, and compare with the designer's parts table
before assuming a mistake (<http://docs.cherglowtech.com/>).

## Read and measure

Write the answers in
[reverse-engineering/04-open-points.md](reverse-engineering/04-open-points.md).

| Look at | Expect | If not |
| --- | --- | --- |
| The metal shield on the DevKit | `ESP-WROOM-32` or `ESP32-WROOM-32`; 2 x 15 pins | the listing says ESP32-S3. An S3 board needs other pin numbers and another build of our firmware: stop and ask before flashing anything |
| The chip next to the DevKit's USB socket | `CH340` | `CP2102` works too; it only changes the port name |
| A motor can, with calipers | 8.5 mm across, 20 mm long | 7 x 16 mm is a "716" motor: weaker, other propellers, and the model in `params.toml` is wrong |
| A motor shaft | 1.0 mm (or 1.2) | decides which spare propellers fit |
| A propeller, tip to tip | about 75 mm; A or B moulded near the hub | |
| The board's silkscreen | `XW_Z1 V2.0` | another revision: the designators may differ; **the silkscreen is the authority over every table here** |
| The bar printed at each diode position | one end of D1..D4 has a line or a thick mark | take a sharp photograph now, before solder hides it |
| The DevKit's two pin rows against the board's header positions | it drops in: same row spacing | some 30-pin boards are wider: do not solder the headers until it fits |

Take a photograph of the bare board from above, straight and sharp, both sides. It is the
reference for every "where does this go" question later, and the first real picture this
repository will have.

## Not in the box

- **Battery.** One cell (1S) lithium polymer, 3.7 V, PH 2.0 plug, around 900 mAh, **25C or
  more**. The cells you have from toys may run the board and sag under four motors: fine for
  the bench, not for flight. Buy two real ones. Polarity of the plug is not standard: it is
  measured before first use (manual, step D1).
- **A charger** for one-cell packs with that plug, and something fireproof to charge in.
- **A USB cable that carries data.** Many micro-USB cables only charge; with one of those no
  serial port appears and nothing else is wrong.
- **Tools**: [02-tools.md](02-tools.md).
