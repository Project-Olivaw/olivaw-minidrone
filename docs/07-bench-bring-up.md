# 7. Bench bring-up: prove every pin, propellers off

**Propellers off for this whole page.** They are still in the bag.

This is where the guesses meet the board. One check at a time, from the ones that cannot hurt
(USB only) to the ones that turn a motor. Nothing here has been done on real hardware: the
desktop app was tested against a simulated drone, and the firmware has never booted on a chip.
If a step behaves differently from what is written, stop and write it down; that is a finding,
not a failure.

You need: our firmware on the DevKit ([06](06-flash-our-firmware.md)), the DevKit on the
board, the four motors plugged in (manual E1), the bench app (`desktop/`, its
[README](../desktop/README.md) has every option), a multimeter, tape.

## 1. USB only: is anybody there?

Battery unplugged.

```sh
cd desktop
cargo run --release -- --list-ports
cargo run --release -- --headless --port /dev/cu.usbserial-XXXX --seconds 5
```

The headless run only listens. It prints the firmware version, the protocol version, the
sensor's identity and the telemetry rate, and exits 0 if a drone answered. It never spins
anything. Expect: protocol 2, `WHO_AM_I 0x70`, about 25 frames a second.

Then the window:

```sh
cargo run --release -- --port /dev/cu.usbserial-XXXX
```

## 2. The sensor

Telemetry tab, drone flat on the table. Write the numbers down.

| Do | Expect | If not |
| --- | --- | --- |
| Nothing | the gyro calibrates at boot (LED blinking fast, then one flash a second); rates near zero | it keeps blinking: the drone is moving, or the sensor is noisy |
| Flat | acceleration about (0, 0, +1) g | z near -1: the module is upside down in the model. Any other axis near 1: turned. Change `mount_rotation` |
| Nose down by hand | the sign listed beside `mount_rotation` in `hardware/params.toml`; pitch goes **positive** | pitch and roll exchanged: the module is turned 90 degrees |
| Left side up | roll goes **positive** | negative: mirrored |
| Turn it counter-clockwise, seen from above | yaw rate positive | |

The pin check tab walks through the same steps and records them. Then run the **level
calibration** with the drone on a surface you have checked with a level or a phone: the
answer must be "done", and roll and pitch then read within half a degree.

## 3. Battery in

Clear the table around the motors. **Expect the two front motors to twitch** when the battery
goes in and at every reset: their control pins pull up for a moment before the firmware takes
them ([derivations/07-mosfet-stage.md](derivations/07-mosfet-stage.md)). A twitch is not a
fault. A motor that **keeps** turning is: unplug at once
([12-troubleshooting.md](12-troubleshooting.md)).

Now compare the battery voltage in the app with the multimeter on the battery pads. Within
3 percent: good. Otherwise do the two-point calibration
([derivations/06-battery-adc.md](derivations/06-battery-adc.md)) before trusting the low and
critical thresholds.

## 4. The motors, one at a time

Put a small tape flag on each motor shaft. Hold the drone down with a strap or a weight on the
battery bracket; a motor without a propeller still makes the drone walk.

1. Tick **"The propellers are OFF the motors"**. Look at them when you tick it. The drone
   answers with a token; without it the firmware refuses every motor test.
2. Pin check tab, motor steps. Each one runs **one output at 10 percent for one second** and
   asks which motor turned, and which way seen from above.
3. If a motor only hums at 10 percent, use the Motor test tab at 15 or 20 percent. The limit
   is 30 percent and 3 seconds, in the firmware and in the app.

| Output | Must turn | Direction, from above `[measure]` | Wires | LED |
| --- | --- | --- | --- | --- |
| M1 | front right | counter-clockwise | black and white | LED2 |
| M2 | rear right | clockwise | red and blue | LED3 |
| M3 | rear left | counter-clockwise | black and white | LED4 |
| M4 | front left | clockwise | red and blue | LED5 |

"Front" is the antenna end of the DevKit. The directions are the vendor's table; one
independent firmware for this board states the opposite ([sources.md](sources.md),
disagreement 7). **This test is what decides.** Three outcomes:

- **All four as in the table.** Done.
- **One motor on the wrong corner**, or two exchanged: two motor plugs are swapped, or the
  DevKit is shifted. Fix the hardware, not the software.
- **A motor turns the wrong way**: its two wires are swapped in the plug. Lift the latch of
  each contact with a needle and exchange them. Which wire colour is plus is not stated
  anywhere, so this is expected on some kits. If **all four** are opposite to the table and
  the wire colours match the table, then the table is wrong for this kit: change `spin` in the
  four `[[motor]]` blocks of `hardware/params.toml`, exchange the A and B propellers'
  positions accordingly, regenerate, and write it up.

What must be true at the end: diagonal motors turn the same way, neighbours opposite, and the
firmware's table says what the motors really do. Press **Write the report**; copy the file
from `desktop/reports/` to `docs/bench/` and commit it.

## 5. STOP

Start a 3 second motor test and press the red button, or the space bar, in the middle. The
motor stops at once and the top bar says the stop was acknowledged. Then start a test and pull
the USB cable: the motor stops when its time is up, never later than 3 seconds. Then start a
test and unplug the battery. All three must work before going on.

## 6. A rehearsal with the phone, still without propellers

The phone app ([10-phone-app.md](10-phone-app.md)) is the only thing that can arm the drone.
Hold the drone down. Battery in, USB out, phone on the drone's network.

| Do | Expect |
| --- | --- |
| Hold to arm with the drone tilted, or moving, or the throttle up | refused, and the screen says why |
| Arm, level and still | LED steady, motors still off (throttle at zero) |
| Raise the throttle a little | all four turn; the app caps the throttle at 30 percent ("tethered mode") |
| Tilt the drone by hand | the motors on the low side speed up |
| Press STOP | motors off at once, state disarmed |
| Arm again, throttle up, then turn the phone's Wi-Fi off | within half a second the motors start slowing; off within two seconds; reason "link loss" |
| Arm again, throttle up, tip the drone past 65 degrees | motors off at once; reason "tilt" |

Every line of this table is also a test in `firmware/mini-core/tests/`. Here it runs for the
first time with real electricity.

## What to write down

The pin-check report, the readings of step 2 and 3, whether the front motors twitched, the
gate voltage of Q1 and Q4 in reset if you measured it, and the loop rate the app reports
(nominal 500 Hz). They go into
[reverse-engineering/04-open-points.md](reverse-engineering/04-open-points.md).

Next: battery strap, bumper and propellers (manual, chapter F), then the stock firmware's
flight ([05](05-stock-firmware.md), part B), then [08-tether-rig.md](08-tether-rig.md).
