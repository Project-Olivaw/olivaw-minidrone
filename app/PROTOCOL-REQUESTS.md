# Protocol requests from the phone app

`docs/protocol.md` (version 2, commit 26d37d4) is the authority. Everything the app sends and
reads is in it and is checked against `fixtures/proto.json`. Nothing below blocks the app; these
are the places where the app had to choose because the document does not say, written down so
the choice can be confirmed or changed in the document.

## Open

1. **Order and loss of replies.** The document gives every reply a sequence number but does not
   say whether it is one counter for all reply types, or that a receiver may use it to detect
   reordering. The app does not use it: it drops a Telemetry frame whose `ms` is up to 2 s older
   than the newest one it has (a late datagram) and accepts one that is older than that (a
   rebooted drone). Request: say what the reply sequence number may be relied on for.

2. **Two ground stations.** "The drone answers and sends telemetry to whoever sent the last valid
   frame." A second phone or the desktop app sending a single Ping over Wi-Fi therefore takes
   the telemetry away from the phone that is flying; that phone then sees its link as lost and
   sends zero throttle, while the drone still follows its setpoints. Request: while armed, keep
   telemetry with the sender of the setpoints, or state that a second station must not talk.

3. **Constants the app cannot generate.** `app/src/drone/params.generated.ts` has the link
   timeout and the arming limits, but not the failsafe ramp (1.5 s in the document), the session
   timeout (10 s in the document), the tilt limit, the hold time of the critical battery
   voltage, or the voltage under which no battery is reported. The simulated drone in the app
   types the first two from the document and invents the last three ("sim only" in
   `src/features/link/logic/simDrone.ts`: 65 degrees, 1 s, any voltage above zero). Request:
   export them from `hardware/params.toml` through `mini codegen`, and give the tilt limit and
   the battery rule in the behaviour section, since they change what `reason` the pilot sees.

4. **Link quality.** There is no signal strength in Telemetry or Status. The app shows the share
   of the expected telemetry frames (50 Hz) that arrived in the last second, and the round trip
   of a Ping. Request (optional): the access point's RSSI for the connected station in Status.

5. **A protocol version the app does not speak.** The document says to bump `proto` when a
   layout changes, not what a client should do when it meets another number. The app refuses to
   arm unless Info says `proto` = 2, and shows why. Request: confirm that rule.

## Settled by version 2 (kept for the record)

- Every Stop frame is answered with its own Ack `ok`, in every state, so a ground station may
  repeat Stop until it sees one. The app does exactly that (every 40 ms).
- Status (`0x86`) and Token (`0x85`) are decoded. The app shows the loop rate measured from
  `ticks` in its developer menu. It never sends PropsOff or MotorTest, so it never holds a token.
