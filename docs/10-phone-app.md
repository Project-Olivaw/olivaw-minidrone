# 10. The phone app and the desktop app

Two programs talk to our firmware, with one protocol ([protocol.md](protocol.md), version 2).
They are split on purpose so that neither can do the other's dangerous thing.

| | Desktop bench app (`desktop/`) | Phone app (`app/`) |
| --- | --- | --- |
| For | the bench: propellers off | flying |
| Link | USB serial (also Wi-Fi) | the drone's Wi-Fi |
| Can spin one motor at low duty | yes, after the propellers-off confirmation | **no**: it has no code that sends a motor test |
| Can arm and fly | **no**: it has no code that sends arm or a setpoint | yes |
| Calibrations | gyro, level | |
| Telemetry | plots, raw sensor values, CSV recording | link, battery, attitude, state |
| STOP | always | always |

Each has its own README with everything it does, its safety rules, and an honest list of what
was never tested on hardware: [desktop/README.md](../desktop/README.md),
[app/README.md](../app/README.md). Neither has ever talked to a real drone.

## The phone app in five lines

```sh
cd app
pnpm install
pnpm verify
pnpm ios        # or: pnpm android. A development build on a connected phone
```

- It needs a **development build**; Expo Go cannot run it, because UDP is native code.
- Join the drone's network in the phone's Wi-Fi settings: `olivaw-mini-` and four hex digits,
  password `props-off-1st` unless you changed it. The phone will say there is no internet.
  That is correct. On some phones mobile data has to be off for the app to reach the drone.
- The connect screen shows the link. The fly screen has the two sticks, hold-to-arm and STOP.
- **Tethered mode is the default**: the throttle is capped at 30 percent until "Free flight"
  is turned on in the settings. Leave it off until [09-first-flight.md](09-first-flight.md).
- With no drone, the developer menu has a simulated one. Use it to learn the sticks.

## The desktop app in five lines

```sh
cd desktop
cargo run --release -- --list-ports
cargo run --release -- --port /dev/cu.usbserial-XXXX
cargo run --release -- --simulate          # no hardware
```

Its use on the bench is [07-bench-bring-up.md](07-bench-bring-up.md).

## Rules for two ground stations

- One program per serial port. Close the serial monitor before opening the bench app.
- Over Wi-Fi the drone sends telemetry to one station. While it is armed, telemetry stays with
  the station that had it. Do not connect a second station over Wi-Fi to a drone that is
  flying, except to stop it: a Stop is obeyed from anybody.
- The propellers-off token belongs to the station that ticked the box. Another station's tick
  replaces it; arming clears it.

## It does not talk to the stock firmware

The stock firmware serves its own web page ([05-stock-firmware.md](05-stock-firmware.md)).
Our apps only speak our protocol. If the phone app says it finds no drone on the network
`XW_Drone_WiFi`, that is why.

## If you write your own client

`docs/protocol.md` is the authority; `fixtures/proto.json` has every frame as bytes, and the
firmware, the simulator, the desktop app and the phone app are all tested against that one
file. A new client that decodes the fixtures is most of the way there. A client that meets a
protocol version it was not written for must not arm and must not run a motor test.
