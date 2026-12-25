# Protocol requests from the phone app

`docs/protocol.md` (version 2, commit 26d37d4) is the authority. Everything the app sends and
reads is in it and is checked against `fixtures/proto.json`. Nothing below blocks the app; these
are the places where the app had to choose because the document does not say, written down so
the choice can be confirmed or changed in the document.

## Open

1. **Link quality.** There is no signal strength in Telemetry or Status. The app shows the share
   of the expected telemetry frames (50 Hz) that arrived in the last second, and the round trip
   of a Ping. Request (optional): the access point's RSSI for the connected station in Status.

## Settled on 25 December 2026

- **Constants the app could not generate.** The failsafe times, the session timeout, the tilt limit, the hold time
  of the critical battery voltage and the voltage under which no battery is reported now come from
  `hardware/params.toml` through `mini codegen`, for the simulated drone in the app and its tests.

## Answered in commit 9ebfca0 (kept for the record)

- **Order and loss of replies.** The drone numbers everything it sends from one counter; it may
  be used to notice loss, not to reorder, and `ms` tells a late datagram from a reboot. That is
  what the app does: it drops a Telemetry frame whose `ms` is up to 2 s older than the newest
  one it has and accepts one older than that as a rebooted drone.
- **Two ground stations.** While armed or in failsafe, telemetry stays with the station it was
  already going to, so a second station's ping no longer blinds the phone that is flying.
- **Tilt, IMU and battery rules** are in the behaviour section. The simulated drone follows
  them, with the numbers of `params.generated.ts`.
- **Another protocol version.** "Must not arm ... may show telemetry and may always send Stop":
  the app refuses to arm unless Info says `proto` = 2, shows why, and STOP is never gated.

## Settled by version 2 (kept for the record)

- Every Stop frame is answered with its own Ack `ok`, in every state, so a ground station may
  repeat Stop until it sees one. The app does exactly that (every 40 ms).
- Status (`0x86`) and Token (`0x85`) are decoded. The app shows the loop rate measured from
  `ticks` in its developer menu. It never sends PropsOff or MotorTest, so it never holds a token.
