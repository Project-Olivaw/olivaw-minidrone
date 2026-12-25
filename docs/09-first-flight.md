# 9. First free flight on our firmware

Not flown. This page is the list of conditions under which it may be tried, and the plan for
the first minute.

## The gate: all of these, in writing

| # | Condition | Where |
| --- | --- | --- |
| 1 | The drone has hovered on the stock firmware | [05](05-stock-firmware.md), part B |
| 2 | The bench report shows every motor on its corner, turning as the firmware's table says, and the sensor's signs right | [07](07-bench-bring-up.md) |
| 3 | STOP, link loss and tilt cut were seen working with propellers off | [07](07-bench-bring-up.md), step 6 |
| 4 | Rig tests 1 to 6 passed, with the gains that are now on the drone | [08](08-tether-rig.md) |
| 5 | Nothing was changed since: no gain, no constant, no propeller, no firmware build | |
| 6 | The battery reading is calibrated and the cell is fresh (above 4.0 V at rest) and rated 25C or more | [derivations/06](derivations/06-battery-adc.md) |
| 7 | `scripts/verify.sh` is green on the commit that was flashed | |

If any line is missing, the answer is the rig, not the room. If something is changed after
the rig passed (a gain, the firmware), the rig comes again first.

## The room

- Indoors, no wind, doors closed, pets and people out. At least five metres clear all round: when the link is
  lost the drone comes down by itself, and it drifts while it does ([how far](derivations/08-floor.md)).
- A soft floor: carpet, a mat, a bed cover. The first landings are falls from 30 cm.
- The bumper on. It protects walls and propeller tips. **It is not a cage**: fingers reach the
  blades from above and below.
- Eye protection. A second person at the battery is welcome, standing behind you.
- Outdoors is for later, and has rules: [13-safety.md](13-safety.md).

## The plan for the first minute

Phone app, "Free flight" turned on in the settings: this lifts the 30 percent throttle cap,
which is below hover. Sticks: left is throttle and turn, right
is tilt. The throttle stick stays where the thumb leaves it.

1. Drone on the floor, two metres away, tail towards you, level. Battery in; do not touch it
   until the LED has stopped blinking fast (gyro calibration).
2. Check the app: link good, battery above 3.9 V, no reason shown against arming.
3. Hold to arm. LED steady. Motors still off.
4. **Hop first.** Throttle up smoothly until the drone gets light and lifts a hand's width,
   then straight back down. One second in the air. The model says it lifts near 58 percent of
   the throttle stick (which is 72 percent motor duty); the truth is whatever the motors give.
5. Look at how it left the ground:
   - straight up: go on;
   - **tips over on the spot or spins hard**: STOP. That is a sign error, not tuning. Bench;
   - drifts steadily one way: land. Level calibration on a level surface, or a trim of a
     degree or two in the app, then again.
6. Three or four hops. Then hold it at knee height for five seconds, and land by lowering the
   throttle gently. Disarm.
7. First battery: nothing more than that. Feel the motors and the transistors (battery out
   first). Warm is normal, hot is not.

**The thumb for STOP is decided before take-off.** STOP cuts the motors at once: from knee
height onto carpet that is a harmless drop. Use it early. A drone that is doing something you
did not ask for does not get a second to think about it.

## What the firmware does for you, and what it does not

| Situation | The firmware |
| --- | --- |
| The phone's link is lost for 0.4 s | levels the drone and comes down slowly, for up to five seconds, until it feels the floor; then motors off. In simulation it lands at about 1 m/s from knee height and 2 m/s from 3 m, one to five metres away. **STOP still works all the way down** |
| Tilted more than 65 degrees | motors off at once |
| The sensor stops answering | motors off within 10 ms |
| Battery under 3.2 V for a second in the air | the same descent as a lost link |
| Battery under 3.75 V at rest | refuses to arm |
| A firmware hang | the watchdog resets the chip; the motors stop |

It does **not** hold height (no barometer, no height sensor: the throttle is yours), it does
not hold position (it will drift with any draught), and it does not hold heading (no
compass). It is a self-levelling drone and nothing more. Flying it is a skill; the first
sessions are short hovers.

## After the flight

- Battery out. Always.
- Note the hover throttle the app showed, the battery voltage at rest before and after, and
  under load. Those three numbers correct the model
  ([11-tuning.md](11-tuning.md)).
- Check the propellers for nicks and that each is still fully on its shaft.
- Charge the cell in its bag, attended, or put it to storage voltage if you are done for the
  week ([13-safety.md](13-safety.md)).

## If it will not lift

Full throttle and it stays on the floor, or needs nearly full throttle: the motors give less
than the model assumed, the battery sags, or the drone is heavier. In that order: try without
the bumper (8 g), try a fresh 25C cell, weigh the drone, then the thrust stand. Do not raise
any limit in the firmware to "help".
