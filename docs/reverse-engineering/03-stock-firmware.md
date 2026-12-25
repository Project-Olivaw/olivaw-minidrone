# The stock firmware, as behaviour

What the vendor's firmware does, described in our own words from reading its source (K4 in
[../sources.md](../sources.md)). **None of its code is in this repository** and none was
translated: see [05-licence.md](05-licence.md). Nothing here was run: the DevKit has not been
flashed. How to flash and fly it is in [../05-stock-firmware.md](../05-stock-firmware.md).

## There are two stock images. Know which one you have

| | The pack's image (K5) | The designer's current image (K13) |
| --- | --- | --- |
| File | `XW-Drone.ino.merged.bin`, 4 194 304 bytes, MD5 `13bc7ee295e952f61b20626a31e79eff` | Cherglow E1 Mini firmware dated 2026-12-14, 4 194 304 bytes |
| Where | the vendor's Baidu pack; republished by a buyer (K7) | linked from the designer's download page (K10), no account |
| Dates from | between 2026-05-15 and 2026-05-20 (B3) | 2026-12-14 |
| Network name | `XW_Drone_WiFi` | `Drone_WiFi` (one page spells it `Drone_WIFI`) |
| Password | `12345678` | `12345678` |
| Controller page | `http://192.168.4.1:8080` | `http://192.168.4.1` |
| Motor PWM | 78 kHz, 10 bits | 25 kHz ("to reduce MOSFET stress", K11) |
| Receiver pin | GPIO16 | GPIO4 in the current upstream source (K11) |
| Our reading of it | source read in full | **not read, not downloaded**: known only from the designer's pages and change log |

The vendor's printed sheet (network `XW_Drone_WiFi`, address `192.168.4.1:8080`) describes the
pack's image. The designer's web manual describes the current one and calls `:8080` "the
address of old firmware". Everything below this line describes **the pack's image**, because
that is the source we read. A network called `ESP_` followed by six characters means the DevKit
still carries its factory test program and no drone firmware at all (K10).

Both are full 4 MiB images written at address 0x0. Writing either erases everything on the
DevKit, including any stored calibration.

## What it is

An Arduino sketch, a fork of the Flix flight controller. Its structure, as behaviour:

- **Sensors.** MPU-6500 on SPI, gyro at 2000 degrees per second, accelerometer at 4 g. A gyro
  bias calibration at start-up: the drone has to be still when it powers on.
- **Estimator.** Gyro integration. The accelerometer corrects it **only while the motors are
  off** and the reading is within 10 percent of 1 g. In the air the attitude is the gyro alone,
  so a long flight slowly leans; landing and waiting a few seconds resets it. No magnetometer:
  heading is not referenced to anything and drifts.
- **Control.** Angle loop feeding a rate loop feeding a mixer; maximum tilt 30 degrees; flight
  modes named raw, acro, stab and auto. Stab (self-levelling) is the default.
- **Motors.** Four PWM channels at 78 kHz and 10 bits. The frequency is not tuned: it is the
  fastest a 10-bit counter runs from the chip's 80 MHz clock.
- **Battery.** GPIO36 through the 10 k over 33 k divider, 16 samples averaged.

## How you talk to it

| Channel | What | Notes |
| --- | --- | --- |
| Wi-Fi access point | network and password above | the drone is `192.168.4.1` |
| Web page | port 8080 | two on-screen sticks, unlock, lock and emergency-stop buttons, and a "debug" button that opens a text console |
| Text console | the same commands on the USB serial port at 115200 baud and in the web page | list below |
| MAVLink | UDP port 14550 | for a ground-station program such as QGroundControl |
| Radio receiver | SBUS on header H3 | pin in doubt, see [04-open-points.md](04-open-points.md) |

The console's messages and prompts are in Chinese. The commands themselves are short Latin
words:

| Command | What it does |
| --- | --- |
| `help` | prints the list |
| `p`, `p name`, `p name value` | show all parameters, show one, set one |
| `preset` | wipe the stored parameters back to defaults |
| `ca` | **accelerometer calibration, six positions** (below) |
| `ps` | print roll, pitch, yaw |
| `psq`, `imu`, `time`, `mot`, `sys`, `wifi`, `rc`, `log` | print the attitude quaternion, the raw sensor, loop timing, the motor outputs, system information, network settings, receiver values, the log |
| `cr` | calibrate a radio receiver's stick ranges |
| `ap name password`, `sta name password` | change the access point, or join an existing network |
| `raw`, `stab`, `acro`, `auto` | choose the flight mode |
| `arm`, `disarm` | **unlock and lock the motors from the console** |
| `mfr`, `mfl`, `mrr`, `mrl` | **motor test: front right, front left, rear right, rear left** (below) |
| `reboot`, `reset` | restart; restart with stored settings wiped |

### The motor test is full power

`mfr`, `mfl`, `mrr` and `mrl` each drive one motor at **100 percent duty for three seconds**,
with no confirmation and no way to stop it but waiting or pulling the battery. The help text
itself says the motors run at full speed and to remove the propellers. An 8520 motor at full
duty with a 75 mm propeller is the most dangerous thing this kit can do on a bench.

If you ever use these commands: propellers off, drone held down, eye protection, fingers away.
Our bench app does the same job at a low duty, one motor at a time, behind a propellers-off
confirmation, and it has a stop button (`desktop/README.md`, `docs/07-bench-bring-up.md`).
Prefer it.

### The calibration: `ca`

The vendor sheet says: press "debug", type `ca`, follow the prompts. The prompts are in
Chinese, so here is what they ask for. Each position is announced, then you have **eight
seconds** to get the drone there and hold it still; then it samples for about a second.

| Step | Position |
| --- | --- |
| 1 of 6 | level on a flat table, the right way up, nose forward |
| 2 of 6 | nose pointing straight up, tail resting on the table |
| 3 of 6 | nose pointing straight down |
| 4 of 6 | right side down, left arm pointing up |
| 5 of 6 | left side down, right arm pointing up |
| 6 of 6 | upside down, level |

About one minute in all. Propellers off: the drone is being turned over in your hands with the
battery connected. Afterwards put it level and type `ps`: the designer's rule (K10) is roll and
pitch within 0.5 degrees is good, within 2 acceptable, above 5 do it again.

Our own firmware does not need the six positions: it calibrates the gyro at boot and takes one
level trim on request ([../derivations/05-imu-mpu6500.md](../derivations/05-imu-mpu6500.md)
says what that gives up).

## What it does when things go wrong

| Situation | The pack's firmware | Ours, for comparison |
| --- | --- | --- |
| Throttle above 5 percent when unlocking | refuses | refuses, and also wants the drone level and still |
| Radio receiver silent | after 1 s: levels and reduces thrust to zero over 10 s | (no receiver support) |
| **Web page silent** | **after 8 s**: the same slow descent | after 0.4 s: levels and comes down in up to 5 s, until it feels the floor |
| Upside down | past about 134 degrees for 1.5 s: motors off | past 65 degrees: motors off at once |
| Battery low on the ground | under 3.5 V: will not unlock | under 3.75 V: will not arm |
| Battery low in the air | under 3.3 V: LED warning; under 3.0 V for about a second: the slow descent | under 3.35 V: warning; under 3.2 V for 1 s: comes down |
| Supply dips (brown-out) | the chip's brown-out detector is switched off at start-up, so a dip does not reset it cleanly | left at the chip's default; behaviour under sag is `[measure]` |
| No battery reading | under 0.5 V the checks are skipped | under 2.5 V: reported as "no battery", arming refused |

The 8 seconds matter for the first flight on stock firmware. If the phone drops the network or
the browser tab goes to sleep, **the drone keeps the last stick positions for eight seconds**,
then takes ten more to come down. Fly it low, in a clear room, and stay within reach of the
battery plug: [../05-stock-firmware.md](../05-stock-firmware.md).

## What we kept, changed and left out

| Stock behaviour | In our firmware | Why |
| --- | --- | --- |
| Web page served by the drone | none: a binary protocol over UDP and USB serial ([../protocol.md](../protocol.md)), a phone app and a desktop bench app | a page cannot enforce "propellers off" and cannot be tested against fixtures |
| 78 kHz PWM | 20 kHz | [../derivations/07-mosfet-stage.md](../derivations/07-mosfet-stage.md) |
| Full-power motor test | 30 percent at most, 3 s at most, one motor, only with a token given after the propellers-off confirmation | see above |
| 8 s link timeout | 0.4 s | a drone this small covers a room in a second |
| Gains typed in by hand | computed from the model with stated margins ([../derivations/04-pid-design.md](../derivations/04-pid-design.md)); a starting point until the rig says otherwise | so that a change of mass or motor has a known effect |
| Accelerometer ignored in flight | used in flight when the reading is near 1 g (a Mahony filter, [../derivations/03-attitude-estimator.md](../derivations/03-attitude-estimator.md)) | so the level reference does not drift during a flight |
| MAVLink, SBUS, flight modes, parameter store, log | not implemented | out of scope until the basic drone flies |

The stock firmware is what the designer and other buyers fly on this board. Ours has flown only
in simulation. That is the reason the stock image goes on first: it tells you whether the
soldering is good before any new software is involved.
