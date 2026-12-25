# 13. Safety

An 80 g drone looks like a toy. Its propellers turn at tens of thousands of revolutions per
minute, its battery can deliver enough current to burn, and its firmware (ours) has never run.
This page is short on purpose. Read all of it.

## The five rules

1. **Propellers off for every bench test.** Flashing, calibration, motor checks, anything new.
   They go on for flight and for the tether rig, and come off again afterwards.
2. **The motors can turn before any firmware runs.** On this board the two front motors' pins
   pull up after reset; with no firmware, a crashed firmware, or during a reset, they can
   move. Flash the DevKit before it meets the board. Never connect the battery with an
   unflashed DevKit plugged in. Expect a twitch at power-up
   ([derivations/07-mosfet-stage.md](derivations/07-mosfet-stage.md)).
3. **Our firmware does not fly free before the tether rig has passed**, and goes back to the
   rig after every change.
4. **Eye protection** for soldering, cutting, and whenever a motor can turn.
5. **The battery plug is the only off switch.** Keep it reachable. Unplug after every session.

## Propellers

- A 75 mm propeller on these motors cuts skin and can injure an eye. Keep face and fingers
  out of the plane of the blades whenever the battery is connected.
- The printed bumper keeps blade tips off walls. **It is not a cage.** Fingers reach the
  blades from above and below.
- Connect the battery with the drone on the floor or held down from below, never in the hand
  with propellers on.
- The stock firmware's console commands `mfr`, `mfl`, `mrr`, `mrl` run a motor at **full power
  for three seconds** with nothing to stop them. Never with propellers on. Our bench app does
  the same check at low power behind a confirmation
  ([07-bench-bring-up.md](07-bench-bring-up.md)).
- A motor that is driven while held still draws its stall current and burns its transistor.
  If a propeller is blocked: STOP, or pull the plug.
- Damaged propellers are replaced, not flown.

## The battery

A one-cell lithium polymer pack. Treated well it is safe; treated badly it burns, and a
lithium fire is hard to put out.

- **Polarity** of the plug is checked with a multimeter before the first use of every cell
  (manual, step D1). This board has no protection against a reversed battery.
- **Charge** with a charger made for one-cell lithium packs, at 1C or less (0.9 A for
  900 mAh), on a surface that does not burn, in a LiPo bag or a metal box, **never
  unattended** and never overnight.
- **Do not discharge under 3.0 V** per cell. The firmware does not arm under 3.75 V at rest, warns at 3.35 V in the air and
  lands at 3.2 V; the board itself draws current as long as the plug is in, with no switch.
  **A battery left plugged in is destroyed in days.**
- **A cell that is swollen, dented, punctured or was hot** is finished. Do not charge it. Take
  it to a battery collection point.
- **Storage**: about 3.8 V per cell, cool, in the bag. Not full, not empty.
- **After a crash**: unplug, look at the cell, and leave it somewhere fireproof for a quarter
  of an hour before charging or pocketing it.
- If a cell vents or burns: do not breathe the smoke; sand or a lot of water; outdoors if it
  can be moved safely with a tool.
- Do not short the plug. A metal table and a loose battery lead are a short waiting to happen.

## Soldering

- Glasses. Flux spits, and cut pins fly.
- Ventilation: the smoke is flux, and it irritates. A fan pulling it away from the face is
  enough.
- The iron goes back in its stand every time, and is switched off when you leave the table. Our
  iron is cordless: a cordless iron left on its stand is still at 350 degrees C.
- Our wire is lead-free, so the tip runs hotter (about 350 degrees C) and the flux smokes faster
  at that heat: keep the fan on. Wash hands afterwards all the same. No food at the bench.
- Isopropyl alcohol burns: cap on, away from the iron.

## Electricity on this board

- Low voltage: no shock hazard. The hazards are heat and fire from a short across the battery.
- The motors' positive side is always on the battery. A motor lead that touches ground runs
  that motor at full power, whatever the firmware does.
- USB alone powers the processor and the sensor, not the motors. That is the safe state for
  flashing.

## Flying

- Indoors first: a clear room, doors closed, people and pets out, a soft floor, low.
- The pilot decides where the STOP thumb is before take-off, and uses it early.
- Our firmware's failsafes are listed in [09-first-flight.md](09-first-flight.md). They are
  tested in simulation and in unit tests, and on the bench in
  [07](07-bench-bring-up.md), step 6. They are not a reason to stand closer.
- The stock firmware keeps flying for 8 seconds after it loses the phone. Fly it low.
- This drone has no height hold, no position hold and no return home. Out of sight is out of
  control.
- The Wi-Fi password of our firmware is in a public repository. Anybody in range who knows it
  can send commands. Change it (`hardware/params.toml`, `[link] ap_password`) before flying
  anywhere other people are.

## Outdoors, and the law

Wind moves an 80 g drone faster than its motors can. Outdoors is for a calm day, an open
field, and a drone that already flies well indoors.

Rules for unmanned aircraft apply to small drones too, and they differ by country and change.
We did not open the official texts, so this repository quotes no weight class, height or
distance. **In Colombia, check the current rules of Aerocivil (the civil aviation authority)
before flying outdoors**; elsewhere, your own authority. In any country: not near airports,
not over people, not over roads, and within sight.

## Children

This is a kit with a soldering iron, a lithium battery and open propellers. With children it
is a project to do together, with an adult's hands on the iron and on the battery.

## If something goes wrong

1. STOP in the app. 2. Battery out, holding the drone from below. 3. Then find out why,
propellers off. Never repeat a test that just surprised you without changing something and
without understanding what happened.
