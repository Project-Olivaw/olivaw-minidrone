# Overview: from a bag of parts to a drone that flies our firmware

**Status: reverse engineered, designed and simulated. Not built yet.** Nobody has soldered this
kit with this guide. Every step was worked out from the schematic, the vendor's source code,
the designer's own documentation and datasheets; every drawing is a drawing. What only the
bench can tell is marked `[measure]` and listed in
[reverse-engineering/04-open-points.md](reverse-engineering/04-open-points.md). When you build
it, you are the first: write down what differs.

## What you bought

An "ESP32 drone DIY kit" (AliExpress 1005013106847900, brand Zave): a bare board printed
XW_Z1 V2.0, bags of surface-mount parts to solder, an ESP32 DevKit, four small brushed motors
and propellers. No battery. The instructions are one sheet and a video on Baidu that cannot be
downloaded from outside China.

It is a relabelled **Cherglow E1 Mini**, an open design. That matters because its designer
publishes everything the Baidu pack hides, with no account:

- the manual, FAQ and current firmware: <http://docs.cherglowtech.com/> (Chinese, with an
  English switch);
- the complete build on video, 22 minutes: <https://www.bilibili.com/video/BV12vsX6xEDa/>.
  We could open its page but not play it from here, so nothing in this guide is taken from
  it. Watch it before soldering: it shows this family of board being built by its designer.

Where every fact in this repository was found, what could not be opened, and where sources
disagree: [sources.md](sources.md). Background reading: [papers/README.md](papers/README.md).

## The plan

The order is chosen so that each stage proves one thing with the least that can go wrong, and
so that nothing new is ever tried with propellers on.

| Stage | What | Proves | Page |
| --- | --- | --- | --- |
| 1 | Unpack, count, measure | you have what the list says; the listing's errors are settled | [01](01-what-is-in-the-box.md), [02](02-tools.md) |
| 2 | Solder the board | | [03](03-soldering.md), the [manual](manual/README.md) |
| 3 | Check with a multimeter, no power | no shorts, diodes the right way | [04](04-electrical-checks.md) |
| 4 | Power the board alone | the 3.3 V rail | [04](04-electrical-checks.md) |
| 5 | Back up the DevKit, flash the stock firmware, DevKit alone | the DevKit works; its motor pins will be held low | [05](05-stock-firmware.md) |
| 6 | Plug the DevKit in, then the motors | | manual, steps D3 and E1 |
| 7 | Flash our firmware, bench checks, **propellers off** | every pin, every motor, the sensor's orientation | [06](06-flash-our-firmware.md), [07](07-bench-bring-up.md) |
| 8 | Battery strap, bumper, propellers | | manual, chapter F |
| 9 | Stock firmware again: calibrate, hover low | **the airframe flies** with firmware known to fly it | [05](05-stock-firmware.md) |
| 10 | Our firmware on the tether rig | our control loop, on one axis, at capped throttle | [08](08-tether-rig.md) |
| 11 | Our firmware, free | | [09](09-first-flight.md), [10](10-phone-app.md) |
| 12 | Measure and tune | the `[measure]` list gets shorter | [11](11-tuning.md) |

When something goes wrong: [12-troubleshooting.md](12-troubleshooting.md). Before anything
spins: [13-safety.md](13-safety.md).

## Five rules that hold everywhere

1. **Propellers off for every bench test.** They go on in stage 8 and come off again whenever
   firmware is flashed or something is being found out.
2. **The motors can turn before any firmware runs.** The two front motors' control pins pull
   up after reset. Flash the DevKit before it meets the board; never connect the battery with
   an unflashed DevKit plugged in; expect a twitch at reset
   ([derivations/07-mosfet-stage.md](derivations/07-mosfet-stage.md)).
3. **Our firmware does not fly free before it has passed the tether rig.**
4. **Eye protection** for soldering, cutting, and every time a motor can turn.
5. **The battery is the off switch.** There is no other. Keep the plug within reach, unplug
   after every session, and treat the cell with respect ([13-safety.md](13-safety.md)).

## What is in this repository

| Path | What |
| --- | --- |
| `docs/manual/` | the soldering and assembly manual: PDF, pictures, one step per picture |
| `docs/00..13` | this guide |
| `docs/reverse-engineering/` | the circuit, the pins, the stock firmware's behaviour, the open points, the licence line |
| `docs/derivations/` | the physics and the design, by hand |
| `docs/protocol.md` | the wire protocol between drone, phone and desktop |
| `docs/sources.md`, `docs/papers/` | where it all came from |
| `hardware/` | `params.toml` (every number), the parts list, our drawings of the circuit, CAD for the jig, bumper and rig |
| `firmware/` | our flight controller in Rust |
| `sim/` | the simulator the firmware flies in, and the loop design |
| `desktop/` | the bench app: telemetry, one motor at a time, calibration, the pin check |
| `app/` | the phone app: two sticks over Wi-Fi |
| `video/` | the tutorial video project |
| `scripts/` | flash, monitor, back up, restore, verify |

## How long, how hard

The soldering is the hard part: about fifty parts, the smallest 1.6 by 0.8 mm. With a
temperature-controlled iron, flux and a magnifier it is an afternoon for a first-timer who
practises on the spare resistors first. One student's replication notes plan the whole build
for a Sunday ([sources.md](sources.md), B9). Everything after the soldering is patience and the
multimeter.
