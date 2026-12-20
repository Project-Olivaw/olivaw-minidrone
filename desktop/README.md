# mini-bench: the bench app

**Written and tested against a simulated drone. Never run against the real board: the kit is
not soldered yet.** See [what was never tested](#what-was-never-tested-on-hardware).

A desktop app (Rust, egui) that talks to the drone over the DevKit's USB serial port while it
sits on the bench with the propellers off. It shows telemetry, spins one motor at a time at a
low duty, runs the gyro and level calibrations, and walks through a pin check that ends in a
written report. It cannot arm the drone: there is no code path here that sends an arm command
or a flight setpoint, and a test asserts it.

```sh
cd desktop
cargo run --release                      # pick the port in the window
cargo run --release -- --list-ports      # a CH340 (vendor 1a86) is marked as the likely DevKit
cargo run --release -- --port /dev/cu.wchusbserial10
cargo run --release -- --simulate        # no hardware: the firmware's core runs in the app
cargo run --release -- --udp             # Wi-Fi: join the drone's network olivaw-mini-... first
cargo run --release -- --headless --port /dev/cu.wchusbserial10 --seconds 5
./verify.sh                              # every check, no hardware needed
```

`--headless` opens no window: it listens, prints what the drone said (firmware, IMU, battery,
telemetry rate) and exits 0 if a drone answered, 1 if not. It never confirms the propellers,
never spins a motor and never calibrates, so it is the first thing to run on a new board.

## The safety rules

These are enforced in `src/session.rs` and `src/stop.rs` and pinned by `tests/safety.rs`. The
firmware enforces its own copy of each (`firmware/mini-core`); the app is the second lock, not
the only one.

1. **Propellers off.** Nothing spins until "The propellers are OFF the motors" is ticked in
   this session, with the drone agreeing. Two layers: the app's own rule (the tick must be made
   in this session), and since protocol 2 the drone's token: the drone answers the tick with a
   number, given to this app only, and every motor test has to carry it. A confirmation the
   drone still holds from an earlier session, or from another ground station, does not count.
   When the drone forgets it (10 s of silence, arming, reboot, another ground station's tick)
   or refuses the token, the box clears and has to be ticked again: look again first.
2. **STOP always works.** The red button and the space bar, from any tab, whatever has the
   focus, connected or not. Three stop frames go out at once and one more every 50 ms until
   the drone acknowledges; the top bar says "STOP not acknowledged, sending..." until it does.
   While a stop is unanswered no motor test is sent.
3. **One motor, low duty, short time.** The duty cap is one constant,
   `MOTOR_TEST_MAX_PERMILLE` (30 percent), and the time cap another, `MOTOR_TEST_MAX_MS` (3 s),
   both in `firmware/mini-params`, generated from `hardware/params.toml`. A drone that reports
   larger limits does not raise them. A longer time is shortened before it goes on the wire.
4. **An armed drone is refused.** If telemetry says armed or failsafe, the Spin buttons and the
   checkbox are disabled and `motor_test` returns a refusal without sending anything.
5. **A test that overruns is stopped.** If the drone still reports a motor test 400 ms after
   its time was up, the app sends STOP by itself and says so. That would be a firmware fault.
6. **Disconnecting sends STOP first**, and so does the end of a headless run.

What the app cannot do for you: see the propellers, hold the drone down, or cut the battery.
On this board the motors' positive side goes straight to the battery, and USB alone does not
feed them. If anything looks wrong, unplug the battery.

## What is in the window

- **Connection**: the serial ports (CH340 first), UDP to the drone's access point
  (`192.168.4.1:2392`), or the simulated drone.
- **Motor test**: one slider per motor with its position and expected spin, and a duration.
  While a test runs the panel names the motor and counts down the time left, as the drone
  reports them.
- **Calibration**: gyro (keep still) and level (flat on a level table), with the instructions
  on screen. The answer arrives when the calibration ends, under "Answers from the drone".
  Both live in the drone's RAM: a reboot forgets them.
- **Telemetry**: attitude, rates, body acceleration, motor duty, battery and control tick as
  rolling plots (12 s over serial); raw gyro and accelerometer counts, WHO_AM_I, the firmware
  state, why it last disarmed, the loop rate (measured from the drone's tick count, nominal,
  and worst case).
- **Pin check**: ten steps (IMU identity, battery reading against a multimeter, flat, nose
  down, left side up, turn counter-clockwise, then each motor output). A motor step spins one
  output at 10 percent for 1 s and asks which motor turned and which way, seen from above.
  An answer can only be recorded after the drone accepted the spin. Expected, from
  `hardware/params.toml`: M1 front right and M3 rear left counter-clockwise, M2 rear right and
  M4 front left clockwise (the vendor sheet puts propeller A on front left and rear right, B on
  front right and rear left; check the letter-to-direction mapping against the propellers in
  your hand, it is not verified here). "Write the report" saves
  `reports/pin-check-<date>.md` with what was seen and what to change for each failure.
- **Log**: the firmware's text, which shares the serial line with the frames.

## Files it writes

Both folders are relative to where the app is started (run it from `desktop/`) and ignored
by git. Timestamps in names are UTC.

| File | What |
|---|---|
| `logs/bench-<stamp>-telemetry.csv` | every telemetry frame: host and drone time, state, flags, attitude, rates, acceleration, raw counts, duties, battery, timing |
| `logs/bench-<stamp>-events.csv` | `host_ms,kind,text`: commands sent, the drone's answers, firmware log lines, safety events, link open and close |
| `reports/pin-check-<stamp>.md` | the pin-check report; copy the one you want to keep into `docs/bench/` and commit it |

One pair of log files per connection. `--log-dir <dir>` moves them, `--no-log` turns them off.

## The screenshots

`screenshots/telemetry.png` and `screenshots/pin-check.png` are real captures of this app,
taken by the app itself (`--simulate --demo --screenshot <file>`), connected to the simulated
drone. The demo script ticks the propellers box, starts a motor test and presses STOP in the
middle of it through the same calls as the buttons. The simulated drone is the real
`mini-core` running in this process with a made-up IMU and battery: the pictures show the app,
not a drone. No picture here shows real hardware.

## What was never tested on hardware

Everything. Specifically, nobody has yet seen:

- the serial port open against a real CH340 DevKit, and whether opening it resets the board
  (DTR and RTS are released right after opening; macOS may still pulse them);
- frames and log text sharing a real 115200 baud line, with real noise and a real boot banner;
- UDP against the real access point (the test uses a stand-in socket on the loopback
  interface);
- a real motor turning, the 10 percent wizard duty being enough to start an 8520 motor, or the
  spin directions in the expected layout;
- STOP against real firmware (the repeat and the acknowledgement are tested against the
  firmware's core in process, and against a wire that drops frames);
- the pin-check thresholds (tilt, turn rate, 3 percent battery error) against a real IMU and
  the real divider on GPIO36;
- the window on Linux or Windows (built and run on macOS only).

## Layout

| Path | What |
|---|---|
| `src/session.rs` | the conversation with the drone: gates, outbox, answers, journal |
| `src/stop.rs` | the STOP latch: repeat until acknowledged |
| `src/wizard.rs`, `src/report.rs` | the pin check and its report |
| `src/record.rs`, `src/pump.rs` | the CSV recorder; one turn of the receive, tick, send loop |
| `src/headless.rs` | the windowless check |
| `src/transport/` | serial port, UDP, simulated drone, and the splitter of frames from log text |
| `src/history.rs` | the rolling traces behind the plots |
| `src/app.rs`, `src/capture.rs`, `src/ui/` | the window, the screenshot mode, the panels |
| `tests/` | safety rules, session and wizard against the simulated drone, headless and recorder, shared protocol fixtures |

## Where the facts come from

- Frames, type bytes, keys, acknowledgement codes: `docs/protocol.md` (version 2),
  `firmware/mini-proto/src/` and the bytes in `fixtures/proto.json` (asserted in
  `tests/fixtures.rs`). The app defines no protocol constant of its own.
  `PROTOCOL-REQUESTS.md` lists what the app asked of the protocol and what version 2 answered.
- What the drone does with each command (the props-off gate, the caps, stop, the 10 s session):
  `firmware/mini-core/src/supervisor.rs` and `commands.rs`. UDP behaviour:
  `firmware/mini-fw/src/tasks/link.rs`.
- Limits, baud rate, access point address and port, motor layout: `firmware/mini-params`,
  generated from `hardware/params.toml`.
- Repository standard: `olivaw-makerkit/docs/robot-repo.md`.

Checks: `./verify.sh` (format, clippy with warnings as errors, tests, release build, a
headless run against the simulated drone).
