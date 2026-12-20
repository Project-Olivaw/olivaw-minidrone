# Storyboard: Olivaw Minidrone

One 16:9 YouTube video, 1920 x 1080 at 30 fps. The data is `src/timeline.ts`; this page is the idea
behind it.

**Nothing is filmed yet.** The kit is still loose parts, so every footage slot is a placeholder
that says what to record. The cards and the explainer are drawn in code and already render.

## Concept

**"Solder your own drone."** The viewer first sees a small drone lift off a table, then the bag of
loose parts it started as. Next they understand the one circuit that is repeated four times on the
board (a pin, a transistor, a motor, and three small parts that keep it alive), which is what makes
the soldering order and the polarity warnings make sense. At the end they can solder the same kit,
check it with a multimeter before the battery ever goes in, fly it on the firmware it came with,
and see our own firmware meet it on the bench.

- **Voice:** short lines in English, one idea each. Lines are in `SHOTLIST.md`.
- **Look:** the assembly manual, moving. Step titles, parts and corner pictures come from
  `docs/manual/` when it is built (`prepare.sh` writes `src/manual.json` on every `pnpm sync`);
  until then the video uses the titles in `src/timeline.ts` and no pictures.
- **Rule:** no shot shows propellers on a drone that is on USB, being flashed, or being tested from
  the bench app. Propellers appear in two places only: the stock flight and the hook. Every motor
  test before that is done with a flag of tape on the shaft.

## Reads

| When | Segment | The viewer must understand |
| --- | --- | --- |
| 0:00 | Hook (footage) | it flies, and it began as a bag of parts |
| 0:12 | Title | what this is |
| 0:17 | What is in the box (footage, then parts card) | the board is the frame; forty small parts; the battery is bought apart |
| 0:38 | Tools (footage) | nothing exotic; the multimeter is the one that matters |
| 0:49 | One pin, one transistor, one motor (drawn) | how a motor is driven; what the 47 ohm, the 10 k and the diode are for; flat parts first, meter before battery |
| then | Before the iron, Soldering | parts sorted and named first; smallest to tallest; which parts have a direction |
| then | Checks before power (card, then footage) | four measurements with nothing plugged in decide whether the battery goes in |
| then | First power | battery polarity is measured, not assumed; power without the DevKit first; the DevKit is flashed on its own |
| then | Motors (footage, layout card) | two wire colours, two directions; each motor proven with the propellers off |
| then | Ready to fly | battery, bumper, propellers last |
| then | First flight (footage) | the stock firmware proves the soldering; one honest failure and its cause |
| then | Our firmware (footage, pin card) | propellers come off; the bench app will not spin anything until told so; one motor at a time |
| end | End card | where the files and the sources are; free flight on our firmware is the next video |

## Filming notes

- Camera above the table looking down for build steps, on a plain light surface. Soldering close-ups
  need a macro lens or a phone on a small tripod at about 10 cm; clean the lens of flux smoke.
- Keep the top-left and both bottom corners free of anything important: overlays sit there.
- One step per clip. Start recording, wait a second, do the step once, slowly, wait a second.
- Multimeter shots: the display must be readable in the same frame as the probes.
- Flight shots: low, over a soft floor, bumper on, eye protection on, nobody else in the room.
- The `fail` slot is whatever really goes wrong first. Do not stage it and do not cut it.
- The tether rig (manual build G) is left out on purpose: it belongs to the next video.
