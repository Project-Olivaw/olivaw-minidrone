# Olivaw Minidrone: notes for whoever works in this repository

**Status: reverse engineered, designed and simulated. Not built yet.** Keep that line true:
change it only when the owner reports a bench result, and then say exactly what was done.

## What this is

A reverse-engineered AliExpress ESP32 mini drone kit (board XW_Z1 V2.0, a relabelled Cherglow
E1 Mini): soldering manual, hardware record, our own Rust firmware, a desktop bench app, a
phone app, a tutorial video. Start with `README.md` and `docs/00-overview.md`.

## Rules that do not bend

- **Never invent** a link, a part number, a pin, a marking or a measurement. What is not
  confirmed is tagged `[measure]` and listed in `docs/reverse-engineering/04-open-points.md`.
  Prefer "the silkscreen is the authority" to a guess.
- **Cite only what was opened.** Sources live in `docs/sources.md` with IDs (K, F, B, V, D, T,
  G). Link to them; do not duplicate them.
- **Licence line.** The vendor firmware and Flix may be read for hardware facts and behaviour.
  No line of their code, HTML or documents is copied or translated here, and their binary,
  PDF, STL and pictures are not vendored. See `docs/reverse-engineering/05-licence.md`.
- **Safety is content.** Propellers off for every bench test. The motors can turn before
  firmware runs (GPIO14 and GPIO15 pull up at reset): the DevKit is flashed before it meets
  the board. Our firmware does not fly free before the tether rig. Eye protection. LiPo care.
  Never weaken `firmware/mini-core/tests/{safety,stop,bench,session}.rs` or the bench app's
  propellers-off gate.
- No emojis anywhere. English. They/them for people. Files around 300 lines: split, do not
  grow.
- pnpm, TypeScript strict. Never edit `app/ios` or `app/android`.
- Commits: imperative subject, a body that says why. No AI attribution of any kind. Do not
  push without being asked.

## One source of truth

`hardware/params.toml` holds every number, each tagged `[schematic]`, `[vendor-fw]`,
`[vendor-doc]`, `[bom]`, `[cover-stl]`, `[datasheet]`, `[design]` or `[measure]`. After
changing it:

```sh
cd sim && uv run mini codegen && uv run mini fixtures && cd ..
./scripts/verify.sh
```

Generated, never edited by hand: `firmware/mini-params/src/lib.rs`,
`app/src/drone/params.generated.ts`, `fixtures/*.json`, `hardware/cad/CAD_REPORT.md`, the
drawings in `hardware/schematics/*.png|svg`, and `docs/manual/README.md`, `steps.json`, `img/`
and the PDF.

## Commands

| Task | Command |
| --- | --- |
| Everything | `./scripts/verify.sh` (`--quick` skips the chip build and the apps) |
| Simulator | `cd sim && uv run pytest -q`; `uv run mini design`; `uv run mini report` |
| Firmware, host | `cd firmware && cargo test && cargo clippy --all-targets -- -D warnings` |
| Firmware, chip | `cd firmware/mini-fw && . ~/export-esp.sh && cargo build --release` |
| Flash, monitor | `./scripts/flash.sh`, `./scripts/monitor.sh` (propellers off) |
| CAD | `hardware/cad/cad.sh` |
| Drawings | `cd sim && uv run python ../hardware/schematics/gen_schematics.py` (also `gen_layout.py`, `gen_soldering.py`, `gen_tiles.py`) |
| Manual | `open -a Docker; cd docs/manual && LATEX_IMAGE=cv-latex-es ./build.sh` (`docs` for text only, `pics` for pictures only) |
| Desktop app | `cd desktop && ./verify.sh` |
| Phone app | `cd app && pnpm verify` |

## Things that bite

- **`olivaw-drone` must be checked out next to this repository**: `firmware/` uses its
  `drone-control` crate by path. Do not modify that repository from here.
- `firmware/mini-board` and `firmware/mini-fw` are outside the workspace: they build only for
  `xtensa-esp32-none-elf`, from inside their own folders, after `. ~/export-esp.sh`.
- The protocol crate is `firmware/mini-proto`. A change of any frame layout bumps
  `PROTO_VERSION`, updates `docs/protocol.md`, regenerates `fixtures/proto.json`, and breaks
  `desktop/` and `app/` until they follow: say so.
- "Throttle" in the protocol and the app is a share of full **thrust**; a motor test's "duty"
  is raw PWM duty. 30 percent throttle is 47 percent duty.
- The manual is built with the Olivaw makerkit. Files whose first line says "Olivaw makerkit
  file" are not edited here. Ours are `docs/manual/tools/project.py`, `content_*.py`,
  `shots_*.py`. After a failed LaTeX run, delete `docs/manual/latex/main.fdb_latexmk` before
  building again. Look at every picture and every page after a rebuild.
- The manual's renderer has no matplotlib: 2D drawings are made by `hardware/schematics/*.py`
  and copied in by `shots_a.py` (`DRAWINGS`).
- `video/` imports `docs/manual/steps.json` and `img/`. Step ids (A1 .. G4) are an interface:
  do not renumber them.
- macOS: no CH340 driver needed; `espflash`, not `esptool`. Python that reads third-party
  files runs with `-I`.

## Where things are decided

| Question | File |
| --- | --- |
| What does the drone do in state X? | `firmware/mini-core/src/supervisor.rs`, its tests, `docs/protocol.md` "Behaviour" |
| Which pin? | `hardware/params.toml` `[pins]`, asserted in `firmware/mini-board/src/board.rs` |
| Which gain, and why? | `sim/src/mini_sim/design.py`, `docs/derivations/04-pid-design.md` |
| What is still a guess? | `docs/reverse-engineering/04-open-points.md` |
| Who said so? | `docs/sources.md` |

## When the bench reports

A measurement replaces a `[measure]`: update `params.toml` (tag `[measured <date>]`),
regenerate, run verify, tick the row in the open points, and add what was learnt to
`docs/12-troubleshooting.md`. A bench result that contradicts a document is a correction to
the document, in the same commit.
