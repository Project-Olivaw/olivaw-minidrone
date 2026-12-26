<a href="https://github.com/Project-Olivaw"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/olivaw-lockup-project-dark.png">
  <img src="docs/brand/olivaw-lockup-project-light.png" alt="Project Olivaw" width="300">
</picture></a>

# Olivaw Minidrone

**Status: reverse engineered, designed and simulated. Not built yet.**

A solder-it-yourself ESP32 mini drone kit from AliExpress, taken apart on paper: what it is,
how to solder it, how its circuit works, and our own firmware for it in Rust, with a phone app
to fly it and a desktop app to test it on the bench.

![The drone, as modelled](docs/manual/img/hero.png)

*A rendering of our CAD model, not a photograph. The kit is on the table as loose parts.*

## Why this exists

The kit (AliExpress item 1005013106847900, brand Zave, board "XW_Z1 V2.0", firmware
"XW-Drone") has a listing text that describes a ready-to-fly drone, "no soldering needed".
The DIY variant arrives as a bare board and bags of surface-mount parts 1.6 mm long. The instructions are a
one-page sheet pointing to a 685 MB video on Baidu Netdisk, which needs an account tied to a
mainland China phone number.

So this repository does the job the instructions did not:

- a **soldering and assembly manual** with a picture for every step and a multimeter check
  before any power: [web page](docs/manual/README.md),
  [PDF](docs/manual/olivaw-minidrone-assembly-manual.pdf);
- a **guide** from the box to the first flight, in the order it happens:
  [docs/00-overview.md](docs/00-overview.md);
- the **hardware, documented**: [the circuit](docs/reverse-engineering/01-circuit.md),
  [the pins](docs/reverse-engineering/02-pin-map.md), [the parts](hardware/bom.md), and every
  number in one file, [`hardware/params.toml`](hardware/params.toml);
- **our own firmware** in Rust ([`firmware/`](firmware/)), written from our own derivations
  ([`docs/derivations/`](docs/derivations/01-quadrotor-dynamics.md)), flown in a simulator
  ([`sim/`](sim/)) before it ever meets a motor;
- a **desktop bench app** ([`desktop/`](desktop/README.md)) that spins one motor at a time at
  low power, only after you confirm the propellers are off;
- a **phone app** ([`app/`](app/README.md), React Native) with two sticks;
- **where every fact came from**: [docs/sources.md](docs/sources.md) (77 sources, what could
  not be opened, and thirteen points where sources disagree), and a reading list,
  [docs/papers/README.md](docs/papers/README.md).

## What to buy before the first joint

The kit has no battery, and none of our orders has a 1S pack yet. Still to buy:

- a **1S 3.7 V LiPo with a PH 2.0 plug**, about 500 to 900 mAh, **25C or more**, small enough
  for the bay under the board (about 40 x 25 x 9 mm `[measure]`), and a **1S charger**. Never
  the 2S or 3S packs meant for the other robots;
- **flux** (pen or paste), **pointed tweezers**, **desoldering braid**, a loupe if the phone's
  macro is not enough, small side cutters, isopropyl alcohol and **safety glasses**.

Already on the bench: the Fanttik T1 Max iron, lead-free Sn99.3Cu0.7 wire 0.8 mm (it melts at
227 C, so the tip goes to about 350 C), the multimeter, a logic analyser, a wire stripper, a
silicone mat, heat-shrink and PH 2.0 pigtails. Details and reasons:
[hardware/bom.md](hardware/bom.md), sections 2 and 3.

## What "not built yet" means

Nobody has soldered this kit with this manual, flashed this firmware on a real chip, or flown
it. Everything was derived from the vendor's schematic, the vendor's source code (read, never
copied), the designer's public documentation and manufacturers' datasheets, and checked
against itself: the firmware's flight core passes its tests and flies in simulation; the apps
are tested against a simulated drone; the CAD is checked for collisions.

Anything that only the real kit can decide is tagged `[measure]`. There are about fifty, all
listed with the way to settle each one:
[docs/reverse-engineering/04-open-points.md](docs/reverse-engineering/04-open-points.md).
Every picture in the manual is a drawing; where a part sits in a drawing is a guess, and **the
silkscreen of the real board is the authority**.

If you build it before we do, you are the first. Tell us what was wrong.

## What we found out

- The kit is a relabelled **Cherglow E1 Mini**, an open design. Its designer publishes a
  manual, a FAQ and current firmware with no account at <http://docs.cherglowtech.com/>, and
  the whole build on video: <https://www.bilibili.com/video/BV12vsX6xEDa/>.
- The listing is wrong twice: the board takes a **classic ESP32 DevKit (30 pins)**, not an
  ESP32-S3, and the motors are **8520**, not 716.
- **The two front motors can turn before any firmware runs.** Their control pins pull up after
  reset, which puts about 0.6 V on a transistor that starts conducting between 0.4 and 1.1 V.
  So: flash the DevKit before it is plugged into the board
  ([the calculation](docs/derivations/07-mosfet-stage.md)).
- The stock firmware's motor test commands run a motor at **full power for three seconds**,
  and it keeps flying for **eight seconds** after it loses the phone
  ([its behaviour](docs/reverse-engineering/03-stock-firmware.md)).
- The stock firmware in the kit's download is an old snapshot at 78 kHz PWM; the designer
  later went down to 25 kHz to spare the transistors. Ours uses 20 kHz.

## Safety, before anything else

1. **Propellers off for every bench test.**
2. **The motors can turn before any firmware runs.** Flash the DevKit off the board; never
   connect the battery with an unflashed DevKit plugged in; expect a twitch at reset.
3. **Our firmware does not fly free before it has passed the tether rig.**
4. **Eye protection** for soldering, cutting, and whenever a motor can turn.
5. **The battery plug is the only off switch**, and a lithium cell deserves respect.

All of it: [docs/13-safety.md](docs/13-safety.md).

## Start here

| You want to | Go to |
| --- | --- |
| Build the kit | [docs/00-overview.md](docs/00-overview.md), then the [manual](docs/manual/README.md) |
| Know what to buy (battery, tools) | [hardware/bom.md](hardware/bom.md), [docs/02-tools.md](docs/02-tools.md): what is already on our bench, what is not |
| Just fly the vendor's firmware | [docs/05-stock-firmware.md](docs/05-stock-firmware.md) |
| Understand the circuit | [docs/reverse-engineering/](docs/reverse-engineering/README.md) |
| Understand the control | [docs/derivations/](docs/derivations/01-quadrotor-dynamics.md) |
| Write a client | [docs/protocol.md](docs/protocol.md), `fixtures/proto.json` |
| Fix something | [docs/12-troubleshooting.md](docs/12-troubleshooting.md) |
| Check our sources | [docs/sources.md](docs/sources.md) |

## Print it

[hardware/print/PRINT.md](hardware/print/PRINT.md) lists ready OrcaSlicer files, in printing order: open one, slice, upload, print.
The settings are inside. Sliced, not printed yet: start with the fit test.

## Layout

| Path | What |
| --- | --- |
| `hardware/params.toml` | every dimension and constant, each tagged with where it came from. The CAD, the drawings, the simulator, the firmware and both apps are generated from it or read it |
| `hardware/` | parts list, our drawings of the circuit (`schematics/`), CAD for the soldering jig, the bumper and the tether rig (`cad/`) |
| `firmware/` | Rust. `mini-core` (the flight controller, no hardware in it, tested on the computer), `mini-proto` (wire protocol), `mini-imu` (sensor driver), `mini-board` and `mini-fw` (the ESP32), `mini-sitl` (the core as a process the simulator flies) |
| `sim/` | Python: the physics, the loop design with its margins, and tests that fly the firmware's core |
| `fixtures/` | protocol frames and mixer cases as bytes and numbers: firmware, simulator and both apps are tested against the same files |
| `desktop/` | the bench app (Rust, egui) |
| `app/` | the phone app (Expo, React Native, TypeScript) |
| `video/` | the tutorial video project |
| `docs/` | manual, guide, reverse-engineering record, derivations, protocol, sources |
| `scripts/` | `flash.sh`, `monitor.sh`, `backup-flash.sh`, `restore-flash.sh`, `verify.sh` |

## Check it

```sh
./scripts/verify.sh
```

Runs every check that needs no hardware: the simulator's tests (stability margins, flights,
failsafes), the firmware's tests and its build for the chip, the consistency of everything
generated from `params.toml`, the CAD, the documents' links, and the two apps' own checks. It
needs `uv`, Rust with the Espressif toolchain (`espup`), and for the apps `pnpm`. The firmware
uses the control maths of the Olivaw drone project: check out `olivaw-drone` next to this
repository.

Green means the repository agrees with itself. It says nothing about the real drone.

## Licence and credit

You may build it, change it, share it and sell it, under the [CERN Open Hardware Licence v2, permissive](LICENSE). In short, the licence itself decides:

- **Keep the credit.** The [`NOTICE`](NOTICE) stays with copies and with changed versions, and you add a line that says what you changed and when.
- **Products too.** Whoever gets a product made from this must be able to find that notice: on the product's page, in its manual or on the box.

The line to copy:

> Based on Olivaw Minidrone by Juan Manuel Young Hoyos, Project Olivaw: https://github.com/Project-Olivaw/olivaw-minidrone

If you post a video or a remix, please put the line where people see it.

Not ours, and not in this repository: the vendor's firmware, schematic file, pictures and
binary, and the Cherglow E1 Mini design (CC BY-NC-SA 4.0), whose firmware descends from the
Flix project. We read them to learn facts about the hardware and cite them; we copied none of
it. Where the line was drawn: [docs/reverse-engineering/05-licence.md](docs/reverse-engineering/05-licence.md).
Thanks to the designer of the E1 Mini for publishing the design and its documentation openly,
to the Flix project, and to the buyer who republished the vendor's pack so that others could
read it. All are named in [docs/sources.md](docs/sources.md).

Part of [Project Olivaw](https://github.com/Project-Olivaw).
