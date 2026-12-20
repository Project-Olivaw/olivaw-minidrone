# mini-bench: the bench app

Reverse engineered, designed and simulated. Not built yet.

A desktop app (Rust, egui) that talks to the drone over the DevKit's USB serial port while it
sits on the bench with the propellers off. It shows telemetry, spins one motor at a time at a
low duty, runs the gyro and level calibrations, and walks through a pin check that ends in a
written report. It cannot arm the drone: there is no code path here that sends an arm command
or a flight setpoint.

```sh
cd desktop
cargo run --release                      # pick the port in the window
cargo run --release -- --list-ports
cargo run --release -- --port /dev/cu.wchusbserial10
cargo run --release -- --simulate        # no hardware: the firmware's core runs in the app
```

## What is in the window

- **STOP**, top right, always there, and the space bar does the same from anywhere in the
  window. It sends the stop command three times and is never gated by anything.
- **The propellers are OFF the motors**: a checkbox that tells the drone so. The drone keeps
  the confirmation, not the app: it forgets it after 10 s without a valid frame, on arming and
  on reboot, and the checkbox shows what the drone says.
- **Motor test**: one slider per motor, capped at the limit the drone reports (30 percent),
  for at most 3 s. The drone enforces the cap, the duration and the one-motor rule itself;
  the app only refuses earlier and says why.
- **Calibration**: gyro (keep still) and level (flat on a level table). The answer arrives
  when the calibration ends and shows under "Answers from the drone".
- **Telemetry**: attitude, rates, body acceleration, motor duty, battery, control tick time.
- **Pin check**: ten steps (IMU identity, battery reading against a multimeter, flat, nose
  down, left side up, turn counter-clockwise, four motor outputs). "Write the report" saves
  `desktop/reports/pin-check-<date>.md` (ignored by git; copy the one you want to keep into
  `docs/bench/`).
- **Log**: the firmware's text, which shares the serial line with the frames.

## The screenshots

`screenshots/telemetry.png` and `screenshots/pin-check.png` are real captures of this app,
taken by the app itself (`--simulate --demo --screenshot <file>`), connected to the simulated
drone. The simulated drone is the real `mini-core` running in this process with a made-up
IMU and battery: the pictures show the app, not a drone. No picture here shows real hardware.

## Layout

| Path | What |
|---|---|
| `src/session.rs` | the conversation with the drone: gates, outbox, traces |
| `src/wizard.rs`, `src/report.rs` | the pin check and its report |
| `src/transport/` | serial port, simulated drone, and the splitter of frames from log text |
| `src/app.rs`, `src/ui/` | the window |
| `tests/` | session and wizard against the simulated drone; shared protocol fixtures |

Checks: `cargo test`, `cargo clippy --all-targets -- -D warnings`.
