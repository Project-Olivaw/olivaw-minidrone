# Protocol requests from the bench app

Written while reviewing `desktop/` against `firmware/mini-proto` version 1. Protocol version 2
(commit 26d37d4, `docs/protocol.md`, section "Versions") answered all five, and the app follows
it. Nothing is open, and no feature of the app is limited to the simulated transport.

| # | Request | Status |
|---|---|---|
| 1 | `docs/protocol.md` did not exist | answered: it exists and is the reference |
| 2 | The propellers-off confirmation outlived the ground station that gave it | answered: session token |
| 3 | No way to tell which motor a test drives, or the time left | answered: Status frame |
| 4 | No measured mean loop rate | answered: Status frame |
| 5 | Keep Stop acknowledged `ok` in every state | answered: pinned by `firmware/mini-core/tests/stop.rs` |

## What was asked, and how the app uses the answer

1. **`docs/protocol.md`.** The app was first written from the crate's source and the fixture
   bytes. The document now exists; the README's "Where the facts come from" points at it.

2. **The confirmation outlived its ground station.** An app reopened inside the drone's 10 s
   session, or a second ground station, found the flag already set. Version 2: an accepted
   `PropsOff` confirmed = 1 is answered with a Token frame (`0x85`) to that sender only, and
   `MotorTest` carries the token (payload 7 bytes). The app keeps its own rule as the first
   layer (the tick must be made in this session) and uses the token as the second: it takes
   only the token that answers its newest tick, sends it in every motor test, and clears the
   box when the drone refuses it (`src/session.rs`, `tests/safety.rs`).

3. **Which motor, how long.** The Status frame (`0x86`) after every telemetry frame carries
   `test_motor` and `test_left_ms`. The motor panel shows both while a test runs
   (`src/status.rs`, `src/ui/side.rs`).

4. **Measured loop rate.** Status carries `ticks`; two frames at least 500 ms apart give the
   mean rate, shown beside the nominal and the worst case, and printed by `--headless`.

5. **Stop always acknowledged.** The app's repeat-until-acknowledged latch relies on it; the
   firmware now pins it with a test.

## Noticed while following version 2 (not requests)

- The `info` fixture still says `proto` = 1 on purpose; the app does not check the version
  number, it shows it. A drone on version 1 would refuse nothing but would never send a token,
  so the motor test stays shut with it; the motor panel then says the firmware is older.
- The telemetry flag `FLAG_PROPS_OFF` now means "some ground station holds a token". The app
  shows a warning when the flag is set and the token is not its own.
