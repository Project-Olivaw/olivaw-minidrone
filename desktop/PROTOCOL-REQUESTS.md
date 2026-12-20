# Protocol requests from the bench app

Written while reviewing `desktop/` against `firmware/mini-proto` (protocol version 1) and
`fixtures/proto.json`. Nothing here blocks a feature: motor test, the propellers-off
confirmation, both calibrations, stop with an acknowledgement, information and parameters all
exist, and no feature of the app is limited to the simulated transport. These are things that
would make the bench safer or the app simpler.

1. **`docs/protocol.md` does not exist yet.** `mini-proto/src/lib.rs` and
   `mini-fw/src/tasks/link.rs` name it as the reference. The app was written from the crate's
   source and the fixture bytes. When the document is written, check the app's README section
   "Where the facts come from" against it.

2. **The propellers-off confirmation outlives the ground station that gave it.** The drone
   keeps it until 10 s pass without a valid frame. An app closed and reopened inside those
   10 s, or a second ground station (the phone over UDP while the bench is on serial), finds
   the flag already set. The app now ignores a confirmation it did not give in its own session,
   so this is closed on the app side. A firmware-side fix would be a session token: the drone
   returns a number in the acknowledgement of `PropsOff`, and `MotorTest` has to carry it.

3. **No way to tell which motor a running test drives, or how long is left**, other than the
   four duties. It is enough today. If a wizard ever needs it: motor index and remaining
   milliseconds in the telemetry frame while the state is `MotorTest`.

4. **Loop rate is reported as one tick duration and the worst period** between two telemetry
   frames. The app shows the nominal rate from the information frame and the worst case from
   `period_us`. A count of ticks since the previous telemetry frame would give the measured
   mean rate as well.

5. **Stop is acknowledged per frame, which is what the app's repeat-until-acknowledged relies
   on.** Please keep it that way: `Stop` must always answer `Ok`, in every state, and must
   never be rate-limited or coalesced without an answer.
